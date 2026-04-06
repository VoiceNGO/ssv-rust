use crate::{
    error::Error,
    escape::{check_no_remaining_delimiters, split_on, unescape},
};

/// The type declared for a field in the SSV header.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldType {
    String,
    StringBounded(Option<usize>, Option<usize>),
    Int8,
    Int16,
    Int32,
    Int64,
    Int128,
    UInt,
    UInt8,
    UInt16,
    UInt64,
    UInt128,
    Float32,
    Float64,
    Bool,
    List(Box<FieldType>),
    Tuple(Vec<FieldType>),
}

/// A fully-parsed value produced by the parser.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    Int128(i128),
    UInt(usize), // 'usize' is the default 'uint' in Rust
    UInt8(u8),
    UInt16(u16),
    UInt64(u64),
    UInt128(u128),
    Float32(f32),
    Float64(f64),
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

    pub fn as_int8(&self) -> Result<i8, Error> {
        match self {
            Value::Int8(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int8".into(),
            }),
        }
    }

    pub fn as_int16(&self) -> Result<i16, Error> {
        match self {
            Value::Int16(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int16".into(),
            }),
        }
    }

    pub fn as_int32(&self) -> Result<i32, Error> {
        match self {
            Value::Int32(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int".into(),
            }),
        }
    }

    pub fn as_int64(&self) -> Result<i64, Error> {
        match self {
            Value::Int64(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int64".into(),
            }),
        }
    }

    pub fn as_int128(&self) -> Result<i128, Error> {
        match self {
            Value::Int128(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int128".into(),
            }),
        }
    }

    pub fn as_uint(&self) -> Result<usize, Error> {
        match self {
            Value::UInt(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint".into(),
            }),
        }
    }

    pub fn as_uint8(&self) -> Result<u8, Error> {
        match self {
            Value::UInt8(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint8".into(),
            }),
        }
    }

    pub fn as_uint16(&self) -> Result<u16, Error> {
        match self {
            Value::UInt16(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint16".into(),
            }),
        }
    }

    pub fn as_uint64(&self) -> Result<u64, Error> {
        match self {
            Value::UInt64(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint64".into(),
            }),
        }
    }

    pub fn as_uint128(&self) -> Result<u128, Error> {
        match self {
            Value::UInt128(n) => Ok(*n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint128".into(),
            }),
        }
    }

    pub fn as_float32(&self) -> Result<f32, Error> {
        match self {
            Value::Float32(f) => Ok(*f),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "float".into(),
            }),
        }
    }

    pub fn as_float64(&self) -> Result<f64, Error> {
        match self {
            Value::Float64(f) => Ok(*f),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "float64".into(),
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
                    return Err(Error::InvalidHeader(format!(
                        "unmatched ']' in type expression {:?}",
                        s
                    )));
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(Error::InvalidHeader(format!(
            "unclosed '[' in type expression {:?}",
            s
        )));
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
            return Err(Error::InvalidHeader("empty tuple '[]' is not valid".into()));
        }
        let parts = split_tuple_parts(inner);
        let types = parts
            .iter()
            .map(|p| parse_type_inner(p.trim()))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(FieldType::Tuple(types));
    }

    // Handle length-constrained strings: string(N), string(N..M), string(N..), string(..M)
    if s.starts_with("string(") && s.ends_with(')') {
        let inner = &s["string(".len()..s.len() - 1];
        if let Some((lo, hi)) = inner.split_once("..") {
            let min = if lo.is_empty() {
                None
            } else {
                lo.parse::<usize>().ok().map(Some).ok_or_else(|| {
                    Error::InvalidHeader(format!("invalid string bound {:?} in {:?}", lo, s))
                })?
            };
            let max = if hi.is_empty() {
                None
            } else {
                hi.parse::<usize>().ok().map(Some).ok_or_else(|| {
                    Error::InvalidHeader(format!("invalid string bound {:?} in {:?}", hi, s))
                })?
            };
            if let (Some(n), Some(m)) = (min, max) {
                if n > m {
                    return Err(Error::InvalidHeader(format!(
                        "string range min ({}) > max ({}) in {:?}",
                        n, m, s
                    )));
                }
            }
            return Ok(FieldType::StringBounded(min, max));
        } else if let Ok(len) = inner.parse::<usize>() {
            return Ok(FieldType::StringBounded(Some(len), Some(len)));
        } else {
            return Err(Error::InvalidHeader(format!(
                "invalid string length constraint: {:?}",
                s
            )));
        }
    }

    match s {
        "string" => Ok(FieldType::String),
        "int8" => Ok(FieldType::Int8),
        "int16" => Ok(FieldType::Int16),
        "int" => Ok(FieldType::Int32),
        "int32" => Ok(FieldType::Int32),
        "int64" => Ok(FieldType::Int64),
        "int128" => Ok(FieldType::Int128),
        "uint" => Ok(FieldType::UInt),
        "uint8" => Ok(FieldType::UInt8),
        "uint16" => Ok(FieldType::UInt16),
        "uint64" => Ok(FieldType::UInt64),
        "uint128" => Ok(FieldType::UInt128),
        "float" => Ok(FieldType::Float32),
        "float32" => Ok(FieldType::Float32),
        "float64" => Ok(FieldType::Float64),
        "bool" => Ok(FieldType::Bool),
        other => Err(Error::UnknownType(other.to_string())),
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
        FieldType::StringBounded(min, max) => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            let len = s.chars().count();
            let expected = match (min, max) {
                (Some(n), Some(m)) if n == m => format!("string of exactly {} characters", n),
                (Some(n), Some(m)) => format!("string of {}-{} characters", n, m),
                (Some(n), None) => format!("string of at least {} characters", n),
                (None, Some(m)) => format!("string of at most {} characters", m),
                (None, None) => unreachable!("StringBounded with no bounds; use String instead"),
            };
            if min.is_some_and(|n| len < n) || max.is_some_and(|m| len > m) {
                return Err(Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected,
                });
            }
            Ok(Value::String(s))
        }
        FieldType::Int8 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<i8>()
                .map(Value::Int8)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "int8".into(),
                })
        }
        FieldType::Int16 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<i16>()
                .map(Value::Int16)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "int16".into(),
                })
        }
        FieldType::Int32 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<i32>()
                .map(Value::Int32)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "int".into(),
                })
        }
        FieldType::Int64 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<i64>()
                .map(Value::Int64)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "int64".into(),
                })
        }
        FieldType::Int128 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<i128>()
                .map(Value::Int128)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "int128".into(),
                })
        }
        FieldType::UInt => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<usize>()
                .map(Value::UInt)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "uint".into(),
                })
        }
        FieldType::UInt8 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<u8>()
                .map(Value::UInt8)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "uint8".into(),
                })
        }
        FieldType::UInt16 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<u16>()
                .map(Value::UInt16)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "uint16".into(),
                })
        }
        FieldType::UInt64 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<u64>()
                .map(Value::UInt64)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "uint64".into(),
                })
        }
        FieldType::UInt128 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<u128>()
                .map(Value::UInt128)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "uint128".into(),
                })
        }
        FieldType::Float32 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<f32>()
                .map(Value::Float32)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "float".into(),
                })
        }
        FieldType::Float64 => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            s.parse::<f64>()
                .map(Value::Float64)
                .map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "float64".into(),
                })
        }
        FieldType::Bool => {
            check_no_remaining_delimiters(raw, field_name, remaining)?;
            let s = unescape(raw, delimiters)?;
            match s.as_str() {
                "true" | "1" => Ok(Value::Bool(true)),
                "false" | "0" => Ok(Value::Bool(false)),
                _ => Err(Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "bool".into(),
                }),
            }
        }
        FieldType::List(elem_ty) => {
            if depth >= delimiters.len() {
                return Err(Error::NotEnoughDelimiters {
                    depth,
                    available: delimiters.len(),
                });
            }
            let parts = split_on(raw.trim(), delimiters[depth]);
            parts
                .iter()
                .map(|p| coerce(p, field_name, elem_ty, delimiters, depth + 1))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::List)
        }
        FieldType::Tuple(elem_types) => {
            if depth >= delimiters.len() {
                return Err(Error::NotEnoughDelimiters {
                    depth,
                    available: delimiters.len(),
                });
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
            elem_types
                .iter()
                .enumerate()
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
        FieldType::String => Value::String(String::new()),
        FieldType::StringBounded(_, _) => Value::String(String::new()),
        FieldType::Int8 => Value::Int8(0),
        FieldType::Int16 => Value::Int16(0),
        FieldType::Int32 => Value::Int32(0),
        FieldType::Int64 => Value::Int64(0),
        FieldType::Int128 => Value::Int128(0),
        FieldType::UInt => Value::UInt(0),
        FieldType::UInt8 => Value::UInt8(0),
        FieldType::UInt16 => Value::UInt16(0),
        FieldType::UInt64 => Value::UInt64(0),
        FieldType::UInt128 => Value::UInt128(0),
        FieldType::Float32 => Value::Float32(0.0),
        FieldType::Float64 => Value::Float64(0.0),
        FieldType::Bool => Value::Bool(false),
        FieldType::List(_) => Value::List(vec![]),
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
