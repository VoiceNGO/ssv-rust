use crate::{
    error::Error,
    types::{FieldType, parse_type_with_aliases},
};

/// One field declaration from the header row.
#[derive(Debug, Clone)]
pub struct FieldDef {
    pub name: String,
    pub ty: FieldType,
    /// Raw default string from `name:type=default`, if present.
    /// Applied when the field's cell is empty during parsing.
    pub default: Option<String>,
}

/// Parse the header line into a column layout.
///
/// Each column separated by `primary_delimiter` becomes one entry:
/// - Empty (whitespace-only) columns → `None`  (ignored anchor columns, e.g. the
///   leading/trailing `|` in a markdown-style header)
/// - Non-empty columns → `Some(FieldDef)`
///
/// The caller is responsible for deciding what to do with `None` columns in data rows.
///
/// Also returns the raw `(name, annotation)` pairs for every non-empty column, in
/// document order, for storing in `Config::header`.
pub fn parse_header(
    line: &str,
    primary_delimiter: char,
    aliases: &[(String, FieldType)],
    disable_regex_check: bool,
) -> Result<(Vec<Option<FieldDef>>, Vec<(String, String)>), Error> {
    if line.trim().is_empty() {
        return Err(Error::InvalidHeader("header line is empty".into()));
    }

    let mut layout = Vec::new();
    let mut raw_cols = Vec::new();

    for raw in line.split(primary_delimiter) {
        let raw = raw.trim();
        if raw.is_empty() {
            layout.push(None);
            continue;
        }

        // Split on the FIRST `:` only.
        let colon = raw.find(':').ok_or_else(|| {
            Error::InvalidHeader(format!(
                "field {:?} has no type annotation (expected name:type)",
                raw
            ))
        })?;

        let name = raw[..colon].trim().to_string();
        let annotation = raw[colon + 1..].trim(); // everything after the `:`

        if name.is_empty() {
            return Err(Error::InvalidHeader("field name must not be empty".into()));
        }

        // Split annotation into type part and optional default (`=value`).
        // The `=` must be outside brackets/parens to avoid matching enum or range syntax.
        let (type_part, default_raw) = split_type_default(annotation);
        let ty = parse_type_with_aliases(type_part.trim(), aliases, disable_regex_check)?;
        let default = default_raw.map(|s| s.trim().to_string());

        raw_cols.push((name.clone(), annotation.to_string()));
        layout.push(Some(FieldDef { name, ty, default }));
    }

    Ok((layout, raw_cols))
}

/// Split `annotation` (everything after the `:` in a header column) into a
/// `(type_part, default_part)` pair.  The split point is the first `=` that
/// appears outside any `[...]` or `(...)` bracket pair, because both enum
/// (`string[A,B]`) and range (`int(0..100)`) syntax can contain characters
/// that should not be treated as the default separator.
fn split_type_default(s: &str) -> (&str, Option<&str>) {
    let mut depth_paren: i32 = 0;
    let mut depth_bracket: i32 = 0;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth_paren += 1,
            ')' => depth_paren -= 1,
            '[' => depth_bracket += 1,
            ']' => depth_bracket -= 1,
            '=' if depth_paren == 0 && depth_bracket == 0 => {
                return (&s[..i], Some(&s[i + 1..]));
            }
            _ => {}
        }
    }
    (s, None)
}
