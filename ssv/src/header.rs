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

/// Parse the header line, splitting only on `primary_delimiter`.
/// Returns the ordered list of field definitions.
pub fn parse_header(line: &str, primary_delimiter: char) -> Result<Vec<FieldDef>, Error> {
    if line.trim().is_empty() {
        return Err(Error::InvalidHeader("header line is empty".into()));
    }

    // Header splits ONLY on the primary delimiter; bracket depth not needed
    // here because `[` / `]` / `,` can't be the primary delimiter.
    let all_fields: Vec<&str> = line.split(primary_delimiter).collect();
    // Strip leading and trailing empty fields to support markdown-style headers
    // like `| name:string | age:int |` where surrounding `|` create empty cells.
    let raw_fields: Vec<&str> = {
        let trimmed: Vec<&str> = all_fields.iter().map(|s| s.trim()).collect();
        let start = trimmed.iter().position(|s| !s.is_empty()).unwrap_or(trimmed.len());
        let end = trimmed.iter().rposition(|s| !s.is_empty()).map(|i| i + 1).unwrap_or(0);
        trimmed[start..end].to_vec()
    };
    let mut defs = Vec::with_capacity(raw_fields.len());

    for raw in &raw_fields {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(Error::InvalidHeader(format!(
                "empty field declaration (did you add a trailing {:?}?)",
                primary_delimiter
            )));
        }

        // Split on the FIRST `:` only — field names may not contain `:` but
        // type expressions never start with it, so this is unambiguous.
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
        defs.push(FieldDef { name, ty });
    }

    Ok(defs)
}
