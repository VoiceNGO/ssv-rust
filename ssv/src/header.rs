use crate::{
    error::Error,
    types::{FieldType, parse_type},
};

/// One field declaration from the header row.
#[derive(Debug, Clone)]
pub struct FieldDef {
    pub name: String,
    pub ty: FieldType,
}

/// Parse the header line into a column layout.
///
/// Each column separated by `primary_delimiter` becomes one entry:
/// - Empty (whitespace-only) columns → `None`  (ignored anchor columns, e.g. the
///   leading/trailing `|` in a markdown-style header)
/// - Non-empty columns → `Some(FieldDef)`
///
/// The caller is responsible for deciding what to do with `None` columns in data rows.
pub fn parse_header(line: &str, primary_delimiter: char) -> Result<Vec<Option<FieldDef>>, Error> {
    if line.trim().is_empty() {
        return Err(Error::InvalidHeader("header line is empty".into()));
    }

    line.split(primary_delimiter)
        .map(|raw| {
            let raw = raw.trim();
            if raw.is_empty() {
                return Ok(None);
            }

            // Split on the FIRST `:` only.
            let colon = raw.find(':').ok_or_else(|| {
                Error::InvalidHeader(format!(
                    "field {:?} has no type annotation (expected name:type)",
                    raw
                ))
            })?;

            let name = raw[..colon].trim().to_string();
            let type_str = raw[colon + 1..].trim();

            if name.is_empty() {
                return Err(Error::InvalidHeader("field name must not be empty".into()));
            }

            let ty = parse_type(type_str)?;
            Ok(Some(FieldDef { name, ty }))
        })
        .collect()
}
