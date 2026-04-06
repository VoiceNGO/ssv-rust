use crate::{
    config::Config,
    delimiters,
    error::Error,
    escape::split_on,
    header::{FieldDef, parse_header},
    traits::FromRow,
    types::{Value, coerce},
};

/// Parse SSV text into a `(Vec<T>, Config)`.
///
/// Delimiter configuration is read from an optional `# DELIMITERS c1 c2 ...`
/// comment line that must appear before the header. If absent, the default
/// delimiters `['|', ';']` are used.
pub fn parse_str<T: FromRow>(src: &str) -> Result<(Vec<T>, Config), Error> {
    let (delimiters, header, data_lines) = split_header_and_data(src)?;

    let config = Config {
        delimiters: delimiters.clone(),
    };
    let field_defs = parse_header(header, delimiters[0])?;

    let primary = delimiters[0];
    let mut rows: Vec<T> = Vec::new();

    for (line_idx, line) in data_lines {
        if is_markdown_separator(line, primary) {
            continue;
        }
        let raw_fields_owned: Vec<&str> = split_on(line, delimiters[0]);
        let raw_fields_owned = strip_outer_empty(&raw_fields_owned);
        let raw_fields = &raw_fields_owned[..];

        let n_header = field_defs.len();
        let n_fields = raw_fields.len();

        if n_fields > n_header {
            return Err(Error::TooManyFields {
                row: line_idx,
                expected: n_header,
                got: n_fields,
            });
        }

        // Build (name, Value) pairs; missing trailing fields become zero values.
        // depth=1 because delimiters[0] was just used for column splitting.
        let mut pairs: Vec<(&str, Value)> = Vec::with_capacity(n_header);
        for (i, def) in field_defs.iter().enumerate() {
            let raw = if i < n_fields {
                raw_fields[i].trim()
            } else {
                ""
            };
            let value = coerce(raw, &def.name, &def.ty, &delimiters, 1)
                .map_err(|e| e.with_field(&def.name))?;
            pairs.push((def.name.as_str(), value));
        }

        rows.push(T::from_row(&pairs)?);
    }

    Ok((rows, config))
}

fn split_header_and_data<'a>(
    src: &'a str,
) -> Result<(Vec<char>, &'a str, Vec<(usize, &'a str)>), Error> {
    let mut delimiters_opt: Option<Vec<char>> = None;
    let mut header: Option<&'a str> = None;
    let mut data: Vec<(usize, &'a str)> = Vec::new();

    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();

        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with('#') {
            if header.is_none() {
                if let Some(delims) = try_parse_delimiter_comment(trimmed)? {
                    if delimiters_opt.is_some() {
                        return Err(Error::InvalidHeader(
                            "multiple # DELIMITERS lines are not allowed".into(),
                        ));
                    }
                    delimiters_opt = Some(delims);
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
    let delimiters = delimiters_opt.unwrap_or_else(|| delimiters::DEFAULT_DELIMITERS.to_vec());

    Ok((delimiters, header, data))
}

/// Try to parse a `# DELIMITERS c1 c2 ...` comment line.
/// Returns `Ok(None)` if the comment is not a DELIMITERS directive.
/// Returns `Ok(Some(chars))` on success, or `Err` on a malformed directive.
fn try_parse_delimiter_comment(line: &str) -> Result<Option<Vec<char>>, Error> {
    // line starts with '#'
    let rest = line[1..].trim_start();
    if !rest.starts_with("DELIMITERS") {
        return Ok(None);
    }
    let after = rest["DELIMITERS".len()..].trim_start();
    if after.is_empty() {
        return Err(Error::InvalidHeader(
            "# DELIMITERS line has no delimiter characters".into(),
        ));
    }
    let chars: Vec<char> = after
        .split_whitespace()
        .map(|token| {
            let mut iter = token.chars();
            let c = iter.next().unwrap();
            if iter.next().is_some() {
                Err(Error::InvalidHeader(format!(
                    "invalid token {:?} in # DELIMITERS line (each delimiter must be one character)",
                    token
                )))
            } else {
                Ok(c)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;

    delimiters::validate(&chars)?;
    Ok(Some(chars))
}

/// Strip both leading and trailing empty (whitespace-only) fields.
fn strip_outer_empty<'a>(fields: &[&'a str]) -> Vec<&'a str> {
    let start = fields.iter().position(|s| !s.trim().is_empty());
    let end = fields.iter().rposition(|s| !s.trim().is_empty());
    match (start, end) {
        (Some(s), Some(e)) => fields[s..=e].to_vec(),
        _ => Vec::new(),
    }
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
    let (delimiters, header_line, _) = split_header_and_data(src)?;
    parse_header(header_line, delimiters[0])
}
