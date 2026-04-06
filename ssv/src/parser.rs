use std::collections::{BTreeMap, HashMap};

use crate::{
    config::Config,
    delimiters,
    error::Error,
    escape::split_on,
    header::{FieldDef, parse_header},
    tables::{Table, Tables},
    traits::FromRow,
    types::{Value, coerce, parse_type_with_aliases},
};

// ── Public entry point ────────────────────────────────────────────────────────

/// Parse SSV text into a [`Tables<T>`].
///
/// Handles single- and multi-table documents.  A new table begins whenever a
/// `#!` directive appears after a table header has already been read.
/// `#! ISOLATED_TABLES` causes each table to start with a fresh default config
/// (except the `isolated_tables` flag itself which is preserved).
pub fn parse_str<T: FromRow>(src: &str) -> Result<Tables<T>, Error> {
    let raw_tables = split_tables(src)?;
    let mut tables: Vec<Table<T>> = Vec::with_capacity(raw_tables.len());
    let mut named: HashMap<String, usize> = HashMap::new();

    for raw in raw_tables {
        let mut config = raw.config;
        let (header_layout, raw_cols) =
            parse_header(raw.header, config.delimiters[0], &config.type_aliases, config.disable_regex_check)?;
        config.header = raw_cols;
        let n_header_cols = header_layout.len();
        let n_real_fields = header_layout.iter().filter(|o| o.is_some()).count();
        let primary = config.delimiters[0];

        let mut rows: Vec<T> = Vec::new();
        let mut inline_comments: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        let mut trailing_comments: Vec<String> = Vec::new();
        let mut pending: Vec<String> = Vec::new();
        let mut row_idx: usize = 0;

        for event in raw.events {
            match event {
                RawEvent::Comment(s) => pending.push(s),
                RawEvent::Data(line_idx, line) => {
                    if !config.disable_markdown_support
                        && is_markdown_separator(line, primary)
                    {
                        // Markdown separators are silently discarded; pending
                        // comments stay buffered for the next real data row.
                        continue;
                    }

                    // Flush pending comments to the upcoming row.
                    if !pending.is_empty() {
                        inline_comments.insert(row_idx, std::mem::take(&mut pending));
                    }

                    let row_cols: Vec<&str> = split_on(line, config.delimiters[0], &config);
                    let n_data_cols = row_cols.len();
                    let max_cols = n_header_cols.max(n_data_cols);
                    let mut pairs: Vec<(&str, Value)> = Vec::with_capacity(n_real_fields);

                    for i in 0..max_cols {
                        let header_col = header_layout.get(i).and_then(|o| o.as_ref());
                        let data_val = row_cols.get(i).map(|s: &&str| s.trim()).unwrap_or("");

                        match header_col {
                            None => {
                                if !data_val.is_empty() {
                                    return Err(Error::TooManyFields {
                                        row: line_idx,
                                        expected: n_real_fields,
                                        got: n_data_cols,
                                    });
                                }
                            }
                            Some(def) => {
                                let effective_raw = if data_val.is_empty() {
                                    def.default.as_deref().unwrap_or(data_val)
                                } else {
                                    data_val
                                };
                                let value =
                                    coerce(effective_raw, &def.name, &def.ty, &config, 1)
                                        .map_err(|e| e.with_field(&def.name))?;
                                pairs.push((def.name.as_str(), value));
                            }
                        }
                    }

                    rows.push(T::from_row(&pairs)?);
                    row_idx += 1;
                }
            }
        }

        // Any remaining pending comments go to trailing_comments.
        if !pending.is_empty() {
            trailing_comments = pending;
        }

        let name = raw.name.clone();
        let idx = tables.len();
        tables.push(Table {
            name: raw.name,
            rows,
            config,
            pre_comments: raw.pre_comments,
            inline_comments,
            trailing_comments,
        });
        if let Some(n) = name {
            named.insert(n, idx);
        }
    }

    Ok(Tables { tables, named })
}

// ── Raw table splitting ───────────────────────────────────────────────────────

/// An event within a table's data section.
enum RawEvent<'a> {
    /// A data row: `(source_line_number, raw_line_text)`.
    Data(usize, &'a str),
    /// A bare `#` comment or blank line, stored for round-trip preservation.
    /// Empty string represents a blank line; otherwise the full comment text.
    Comment(String),
}

struct RawTable<'a> {
    name: Option<String>,
    config: Config,
    header: &'a str,
    /// Comments and blank lines that appeared before the header line.
    pre_comments: Vec<String>,
    /// Ordered events (comments and data lines) after the header.
    events: Vec<RawEvent<'a>>,
}

/// Split the source into one or more raw table segments.
fn split_tables(src: &str) -> Result<Vec<RawTable<'_>>, Error> {
    let mut current_config = Config::default();
    let mut current_name: Option<String> = None;
    let mut current_header: Option<&str> = None;
    let mut current_pre_comments: Vec<String> = Vec::new();
    let mut current_events: Vec<RawEvent<'_>> = Vec::new();
    let mut results: Vec<RawTable<'_>> = Vec::new();

    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();

        if trimmed.is_empty() {
            // Blank line: preserve for round-trip.
            if current_header.is_none() {
                current_pre_comments.push(String::new());
            } else {
                current_events.push(RawEvent::Comment(String::new()));
            }
            continue;
        }

        if trimmed.starts_with('#') {
            if trimmed.starts_with("#!") {
                let directive = strip_comment_prefix(trimmed);

                if current_header.is_none() {
                    // Pre-header directive: apply to current table's config.
                    apply_pre_header_directive(
                        directive,
                        &mut current_config,
                        &mut current_name,
                    )?;
                } else {
                    // Post-header directive: finalize current table and start a new one.
                    results.push(RawTable {
                        name: current_name.take(),
                        config: current_config.clone(),
                        header: current_header.take().unwrap(),
                        pre_comments: std::mem::take(&mut current_pre_comments),
                        events: std::mem::take(&mut current_events),
                    });

                    // Prepare next table's config.
                    current_config = if current_config.isolated_tables {
                        Config { isolated_tables: true, ..Config::default() }
                    } else {
                        Config {
                            // Clear per-table state; retain global settings.
                            header: Vec::new(),
                            ..current_config.clone()
                        }
                    };
                    current_name = None;

                    // Apply the triggering directive to the new table's config.
                    apply_pre_header_directive(
                        directive,
                        &mut current_config,
                        &mut current_name,
                    )?;
                }
            } else {
                // Bare `#` comment: preserve for round-trip.
                if current_header.is_none() {
                    current_pre_comments.push(trimmed.to_string());
                } else {
                    current_events.push(RawEvent::Comment(trimmed.to_string()));
                }
            }
            continue;
        }

        // Non-comment, non-empty line.
        if current_header.is_none() {
            current_header = Some(raw_line);
        } else {
            current_events.push(RawEvent::Data(line_no, raw_line));
        }
    }

    // Finalize the last (or only) table.
    if let Some(header) = current_header {
        results.push(RawTable {
            name: current_name,
            config: current_config,
            header,
            pre_comments: current_pre_comments,
            events: current_events,
        });
    } else if results.is_empty() {
        return Err(Error::InvalidHeader("document has no header line".into()));
    }

    Ok(results)
}

/// Apply a `#!` directive that appears before (or at the start of) a table.
fn apply_pre_header_directive(
    directive: &str,
    config: &mut Config,
    pending_name: &mut Option<String>,
) -> Result<(), Error> {
    if directive.starts_with("TABLE") {
        let rest = directive["TABLE".len()..].trim();
        *pending_name = if rest.is_empty() { None } else { Some(rest.to_string()) };
    } else if directive.starts_with("DELIMITERS") {
        let delims = parse_delimiter_directive(directive, config.escape_char)?;
        config.delimiters = delims;
    } else {
        apply_parser_directive(directive, config)?;
    }
    Ok(())
}

// ── Directive helpers ─────────────────────────────────────────────────────────

/// Strip leading `#!` (or `#`) and whitespace from a comment line.
fn strip_comment_prefix(line: &str) -> &str {
    let rest = &line[1..]; // skip '#'
    let rest = if rest.starts_with('!') { &rest[1..] } else { rest };
    rest.trim_start()
}

/// Parse the `DELIMITERS c1 c2 ...` directive (called after stripping the `#[!]` prefix).
fn parse_delimiter_directive(directive: &str, escape_char: char) -> Result<Vec<char>, Error> {
    let after = directive["DELIMITERS".len()..].trim_start();
    if after.is_empty() {
        return Err(Error::InvalidHeader(
            "DELIMITERS line has no delimiter characters".into(),
        ));
    }
    let chars: Vec<char> = after
        .split_whitespace()
        .map(|token| {
            let mut iter = token.chars();
            let c = iter.next().unwrap();
            if iter.next().is_some() {
                Err(Error::InvalidHeader(format!(
                    "invalid token {:?} in DELIMITERS line (each delimiter must be one character)",
                    token
                )))
            } else {
                Ok(c)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;

    delimiters::validate(&chars, escape_char)?;
    Ok(chars)
}

/// Apply a non-DELIMITERS, non-TABLE parser directive to the config.
/// Unknown directives are silently ignored per spec.
fn apply_parser_directive(directive: &str, config: &mut Config) -> Result<(), Error> {
    if directive.starts_with("DISABLE_BINARY_NUMBERS") {
        config.disable_binary_numbers =
            !is_disabled_off(&directive["DISABLE_BINARY_NUMBERS".len()..]);
    } else if directive.starts_with("DISABLE_OCTAL_NUMBERS") {
        config.disable_octal_numbers =
            !is_disabled_off(&directive["DISABLE_OCTAL_NUMBERS".len()..]);
    } else if directive.starts_with("DISABLE_HEX_NUMBERS") {
        config.disable_hex_numbers =
            !is_disabled_off(&directive["DISABLE_HEX_NUMBERS".len()..]);
    } else if directive.starts_with("DISABLE_RADIX_NUMBERS") {
        let off = is_disabled_off(&directive["DISABLE_RADIX_NUMBERS".len()..]);
        config.disable_binary_numbers = !off;
        config.disable_octal_numbers = !off;
        config.disable_hex_numbers = !off;
    } else if directive.starts_with("DISABLE_EXPONENTIAL_NUMBERS") {
        config.disable_exponential_numbers =
            !is_disabled_off(&directive["DISABLE_EXPONENTIAL_NUMBERS".len()..]);
    } else if directive.starts_with("DISABLE_REGEX_CHECK") {
        config.disable_regex_check =
            !is_disabled_off(&directive["DISABLE_REGEX_CHECK".len()..]);
    } else if directive.starts_with("DECIMAL_SEPARATOR") {
        let rest = directive["DECIMAL_SEPARATOR".len()..].trim();
        config.decimal_separator = parse_single_char(rest, "DECIMAL_SEPARATOR")?;
    } else if directive.starts_with("NUMERIC_SEPARATOR") {
        let rest = directive["NUMERIC_SEPARATOR".len()..].trim();
        config.numeric_separator = Some(parse_single_char(rest, "NUMERIC_SEPARATOR")?);
    } else if directive == "PARENTHETICAL_NEGATIVES" {
        config.parenthetical_negatives = true;
    } else if directive.starts_with("NULL") {
        let rest = directive["NULL".len()..].trim();
        let nc = parse_single_char(rest, "NULL")?;
        if config.delimiters.contains(&nc) {
            return Err(Error::InvalidHeader(format!(
                "NULL character {:?} conflicts with an existing delimiter",
                nc
            )));
        }
        config.null_char = Some(nc);
    } else if directive.starts_with("ESCAPE_CHARACTER") {
        let rest = directive["ESCAPE_CHARACTER".len()..].trim();
        let ec = parse_single_char(rest, "ESCAPE_CHARACTER")?;
        if ec.is_ascii_alphanumeric() || ec.is_ascii_whitespace() || ec == '#' {
            return Err(Error::InvalidHeader(format!(
                "ESCAPE_CHARACTER {:?} is not allowed (must be a non-alphanumeric, non-whitespace, non-# character)",
                ec
            )));
        }
        if config.delimiters.contains(&ec) {
            return Err(Error::InvalidHeader(format!(
                "ESCAPE_CHARACTER {:?} conflicts with an existing delimiter",
                ec
            )));
        }
        config.escape_char = ec;
    } else if directive == "DISABLE-MARKDOWN-SUPPORT" {
        config.disable_markdown_support = true;
    } else if directive == "ISOLATED_TABLES" {
        config.isolated_tables = true;
    } else if directive.starts_with("TYPE") {
        let rest = directive["TYPE".len()..].trim();
        let eq_pos = rest.find('=').ok_or_else(|| {
            Error::InvalidHeader(
                "TYPE directive requires '=' separator: #! TYPE name = type".into(),
            )
        })?;
        let alias_name = rest[..eq_pos].trim().to_string();
        let type_expr = rest[eq_pos + 1..].trim();
        if alias_name.is_empty() {
            return Err(Error::InvalidHeader(
                "TYPE directive requires a non-empty alias name".into(),
            ));
        }
        if config.type_aliases.iter().any(|(n, _)| n == &alias_name) {
            return Err(Error::InvalidHeader(format!(
                "type alias {:?} is already defined",
                alias_name
            )));
        }
        let ty = parse_type_with_aliases(type_expr, &config.type_aliases, config.disable_regex_check)?;
        config.type_aliases.push((alias_name, ty));
    }
    // Unknown directives silently ignored per spec.
    Ok(())
}

/// Returns true if the trailing argument of a DISABLE_* directive is `0`,
/// meaning the flag should be turned off.  An empty trailing string means "on".
fn is_disabled_off(rest: &str) -> bool {
    rest.trim() == "0"
}

fn parse_single_char(s: &str, directive: &str) -> Result<char, Error> {
    let mut chars = s.chars();
    let c = chars.next().ok_or_else(|| {
        Error::InvalidHeader(format!("{} requires a character argument", directive))
    })?;
    if chars.next().is_some() {
        return Err(Error::InvalidHeader(format!(
            "{} argument must be a single character",
            directive
        )));
    }
    Ok(c)
}

/// Returns true if a line consists solely of the primary delimiter, whitespace,
/// and `-` characters AND contains at least one `-`.
fn is_markdown_separator(line: &str, primary_delimiter: char) -> bool {
    !line.is_empty()
        && line.contains('-')
        && line
            .chars()
            .all(|c| c == primary_delimiter || c == '-' || c == ' ' || c == '\t')
}

// ── check_header (used internally / by tests) ─────────────────────────────────

pub fn check_header<T: FromRow>(src: &str) -> Result<Vec<FieldDef>, Error> {
    let raw_tables = split_tables(src)?;
    let first = raw_tables
        .into_iter()
        .next()
        .ok_or_else(|| Error::InvalidHeader("document has no header line".into()))?;
    let (layout, _) =
        parse_header(first.header, first.config.delimiters[0], &first.config.type_aliases, first.config.disable_regex_check)?;
    Ok(layout.into_iter().flatten().collect())
}
