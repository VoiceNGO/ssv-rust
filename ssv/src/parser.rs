use crate::{
    config::Config,
    delimiters,
    error::Error,
    escape::split_on,
    header::{FieldDef, parse_header},
    traits::FromRow,
    types::{Value, coerce, parse_type_with_aliases},
};

/// Parse SSV text into a `(Vec<T>, Config)`.
///
/// Delimiter configuration is read from an optional `#! DELIMITERS c1 c2 ...`
/// directive line that must appear before the header. If absent, the default
/// delimiters `['|', ';']` are used. Other `#!` parser directives (e.g.
/// `#! DISABLE_HEX_NUMBERS`) are also parsed before the header. Bare `#` lines
/// are always treated as pure comments and never processed as directives.
pub fn parse_str<T: FromRow>(src: &str) -> Result<(Vec<T>, Config), Error> {
    let (mut config, header, data_lines) = split_header_and_data(src)?;

    let (header_layout, raw_cols) = parse_header(header, config.delimiters[0], &config.type_aliases)?;
    config.header = raw_cols;
    let n_header_cols = header_layout.len();
    let n_real_fields = header_layout.iter().filter(|o| o.is_some()).count();

    let primary = config.delimiters[0];
    let mut rows: Vec<T> = Vec::new();

    for (line_idx, line) in data_lines {
        if !config.disable_markdown_support && is_markdown_separator(line, primary) {
            continue;
        }

        let raw_cols: Vec<&str> = split_on(line, config.delimiters[0], &config);
        let n_data_cols = raw_cols.len();
        let max_cols = n_header_cols.max(n_data_cols);

        let mut pairs: Vec<(&str, Value)> = Vec::with_capacity(n_real_fields);

        for i in 0..max_cols {
            let header_col = header_layout.get(i).and_then(|o| o.as_ref());
            let data_val = raw_cols.get(i).map(|s: &&str| s.trim()).unwrap_or("");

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
                    // If the cell is empty and a default is declared, coerce
                    // the default string instead of producing the zero value.
                    let effective_raw = if data_val.is_empty() {
                        def.default.as_deref().unwrap_or(data_val)
                    } else {
                        data_val
                    };
                    let value = coerce(effective_raw, &def.name, &def.ty, &config, 1)
                        .map_err(|e| e.with_field(&def.name))?;
                    pairs.push((def.name.as_str(), value));
                }
            }
        }

        rows.push(T::from_row(&pairs)?);
    }

    Ok((rows, config))
}

fn split_header_and_data<'a>(
    src: &'a str,
) -> Result<(Config, &'a str, Vec<(usize, &'a str)>), Error> {
    let mut config = Config::default();
    let mut delimiters_set = false;
    let mut header: Option<&'a str> = None;
    let mut data: Vec<(usize, &'a str)> = Vec::new();

    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();

        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with('#') {
            if header.is_none() && trimmed.starts_with("#!") {
                let directive = strip_comment_prefix(trimmed);
                if directive.starts_with("DELIMITERS") {
                    let delims = parse_delimiter_directive(directive, config.escape_char)?;
                    if delimiters_set {
                        return Err(Error::InvalidHeader(
                            "multiple DELIMITERS lines are not allowed".into(),
                        ));
                    }
                    config.delimiters = delims;
                    delimiters_set = true;
                } else {
                    apply_parser_directive(directive, &mut config)?;
                }
            }
            continue;
        }

        if header.is_none() {
            header = Some(raw_line);
        } else {
            data.push((line_no, raw_line));
        }
    }

    let header =
        header.ok_or_else(|| Error::InvalidHeader("document has no header line".into()))?;
    Ok((config, header, data))
}

/// Strip leading `#` (and optional `!`) and whitespace from a comment line.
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

/// Apply a non-DELIMITERS parser directive to the config.
/// Unknown directives are silently ignored per spec.
fn apply_parser_directive(directive: &str, config: &mut Config) -> Result<(), Error> {
    if directive == "DISABLE_BINARY_NUMBERS" {
        config.disable_binary_numbers = true;
    } else if directive == "DISABLE_OCTAL_NUMBERS" {
        config.disable_octal_numbers = true;
    } else if directive == "DISABLE_HEX_NUMBERS" {
        config.disable_hex_numbers = true;
    } else if directive == "DISABLE_RADIX_NUMBERS" {
        config.disable_binary_numbers = true;
        config.disable_octal_numbers = true;
        config.disable_hex_numbers = true;
    } else if directive == "DISABLE_EXPONENTIAL_NUMBERS" {
        config.disable_exponential_numbers = true;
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
        // Null char must not be an existing delimiter.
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
        let ty = parse_type_with_aliases(type_expr, &config.type_aliases)?;
        config.type_aliases.push((alias_name, ty));
    }
    // Unknown directives silently ignored per spec
    Ok(())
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
/// and `-` characters AND contains at least one `-` — i.e. a markdown table
/// separator row like `| --- | --- |`.
fn is_markdown_separator(line: &str, primary_delimiter: char) -> bool {
    !line.is_empty()
        && line.contains('-')
        && line
            .chars()
            .all(|c| c == primary_delimiter || c == '-' || c == ' ' || c == '\t')
}

pub fn check_header<T: FromRow>(src: &str) -> Result<Vec<FieldDef>, Error> {
    let (config, header_line, _) = split_header_and_data(src)?;
    let (layout, _) = parse_header(header_line, config.delimiters[0], &config.type_aliases)?;
    Ok(layout.into_iter().flatten().collect())
}
