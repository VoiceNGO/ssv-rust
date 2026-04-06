use crate::{error::Error, escape::{split_on, unescape, check_no_remaining_delimiters}};

/// The type declared for a field in the SSV header.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldType {
    String,
    Int,
    Float,
    Bool,
    List(Box<FieldType>),
    Tuple(Vec<FieldType>),
}

/// A fully-parsed value produced by the parser.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    List(Vec<Value>),
    Tuple(Vec<Value>),
}

impl Value {
    pub fn as_string(&self) -> Result<&str, Error> {
        match self {
            Value::String(s) => Ok(s.as_str()),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "string".into(),
            }),
        }
    }

    pub fn as_int(&self) -> Result<i64, Error> {
        match self {
            Value::Int(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int".into(),
            }),
        }
    }

    pub fn as_float(&self) -> Result<f64, Error> {
        match self {
            Value::Float(f) => Ok(*f),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "float".into(),
            }),
        }
    }

    pub fn as_bool(&self) -> Result<bool, Error> {
        match self {
            Value::Bool(b) => Ok(*b),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "bool".into(),
            }),
        }
    }

    pub fn as_list(&self) -> Result<&[Value], Error> {
        match self {
            Value::List(v) => Ok(v.as_slice()),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "list".into(),
            }),
        }
    }

    pub fn as_tuple(&self) -> Result<&[Value], Error> {
        match self {
            Value::Tuple(v) => Ok(v.as_slice()),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "tuple".into(),
            }),
        }
    }
}

/// Parse a type expression from the header. Handles:
///   string, int, float, bool
///   string[], int[], ...
///   [string, int, bool[], ...]
pub fn parse_type(src: &str) -> Result<FieldType, Error> {
    let s = src.trim();
    parse_type_inner(s)
}

fn validate_brackets(s: &str) -> Result<(), Error> {
    let mut depth: i32 = 0;
    for c in s.chars() {
        match c {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth < 0 {
                    return Err(Error::InvalidHeader(
                        format!("unmatched ']' in type expression {:?}", s),
                    ));
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(Error::InvalidHeader(
            format!("unclosed '[' in type expression {:?}", s),
        ));
    }
    Ok(())
}

fn parse_type_inner(s: &str) -> Result<FieldType, Error> {
    validate_brackets(s)?;

    // List MUST be checked before Tuple: `[string, int][]` ends with `[]`
    // and would otherwise be misread as a tuple.
    if s.ends_with("[]") {
        let inner = s[..s.len() - 2].trim();
        if inner.is_empty() {
            return Err(Error::InvalidHeader(
                "list element type is missing (e.g. use 'int[]' not '[]')".into(),
            ));
        }
        let elem = parse_type_inner(inner)?;
        return Ok(FieldType::List(Box::new(elem)));
    }

    // Tuple: starts with `[` (and is not a list, checked above)
    if s.starts_with('[') {
        // ends_with(']') is guaranteed by validate_brackets + starts_with('[')
        // since if it started with `[` and brackets are balanced it must close.
        let inner = s[1..s.len() - 1].trim();
        if inner.is_empty() {
            return Err(Error::InvalidHeader(
                "empty tuple '[]' is not valid".into(),
            ));
        }
        let parts = split_tuple_parts(inner);
        let types = parts
            .iter()
            .map(|p| parse_type_inner(p.trim()))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(FieldType::Tuple(types));
    }

    match s {
        "string" => Ok(FieldType::String),
        "int"    => Ok(FieldType::Int),
        "float"  => Ok(FieldType::Float),
        "bool"   => Ok(FieldType::Bool),
        other    => Err(Error::UnknownType(other.to_string())),
    }
}

/// Split comma-separated type parts inside a tuple, respecting nested `[...]`.
/// Bracket balance is guaranteed by the caller (validate_brackets already ran).
fn split_tuple_parts(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth: i32 = 0;
    let mut start = 0;
    for (i, c) in s.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&s[start..]);
    parts
}

/// Convert a raw field value into a `Value` of the given type.
///
/// `depth` is the index into `delimiters` to use for splitting composite types.
/// Starts at 1 for top-level fields (depth 0 is the column delimiter).
/// Both List and Tuple consume one delimiter level each.
pub fn coerce(
    raw: &str,
    field_name: &str,
    ty: &FieldType,
    delimiters: &[char],
    depth: usize,
) -> Result<Value, Error> {
    // Use trim only for the early-exit empty check. Primitives receive `raw`
    // directly so that unescape can handle structural trimming itself (needed
    // to correctly preserve `\ ` and `\t` at value boundaries).
    if raw.trim().is_empty() {
        return Ok(zero_value(ty));
    }

    let remaining = &delimiters[depth.min(delimiters.len())..];

    match ty {
        FieldType::String => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            Ok(Value::String(unescape(raw, delimiters)?))
        }
        FieldType::Int => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<i64>().map(Value::Int).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "int".into(),
            })
        }
        FieldType::Float => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<f64>().map(Value::Float).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "float".into(),
            })
        }
        FieldType::Bool => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            match s.as_str() {
                "true"  => Ok(Value::Bool(true)),
                "false" => Ok(Value::Bool(false)),
                _ => Err(Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "bool".into(),
                }),
            }
        }
        FieldType::List(elem_ty) => {
            if depth >= delimiters.len() {
                return Err(Error::NotEnoughDelimiters { depth, available: delimiters.len() });
            }
            let parts = split_on(raw.trim(), delimiters[depth]);
            parts.iter()
                .map(|p| coerce(p, field_name, elem_ty, delimiters, depth + 1))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::List)
        }
        FieldType::Tuple(elem_types) => {
            if depth >= delimiters.len() {
                return Err(Error::NotEnoughDelimiters { depth, available: delimiters.len() });
            }
            let parts = split_on(raw.trim(), delimiters[depth]);
            let parts = strip_trailing_empty_strs(&parts);
            if parts.len() > elem_types.len() {
                return Err(Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: format!("tuple of {} elements", elem_types.len()),
                });
            }
            elem_types.iter().enumerate()
                .map(|(i, ty)| {
                    let raw = parts.get(i).copied().unwrap_or("");
                    coerce(raw.trim(), field_name, ty, delimiters, depth + 1)
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Tuple)
        }
    }
}

fn zero_value(ty: &FieldType) -> Value {
    match ty {
        FieldType::String       => Value::String(String::new()),
        FieldType::Int          => Value::Int(0),
        FieldType::Float        => Value::Float(0.0),
        FieldType::Bool         => Value::Bool(false),
        FieldType::List(_)      => Value::List(vec![]),
        FieldType::Tuple(types) => Value::Tuple(types.iter().map(zero_value).collect()),
    }
}

fn strip_trailing_empty_strs<'a>(parts: &'a [&'a str]) -> &'a [&'a str] {
    let mut end = parts.len();
    while end > 0 && parts[end - 1].trim().is_empty() {
        end -= 1;
    }
    &parts[..end]
}
