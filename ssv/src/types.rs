use crate::{
    config::Config,
    error::Error,
    escape::{check_no_remaining_delimiters, split_on, unescape},
};
use regex::Regex;

/// The type declared for a field in the SSV header.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldType {
    String,
    StringBounded(Option<usize>, Option<usize>),
    StringEnum(Vec<std::string::String>),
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
    NamedTuple(Vec<(String, FieldType)>),
    /// A numeric type with an optional inclusive min/max range.
    /// The inner `FieldType` must be a numeric primitive.
    /// Bounds are stored as raw strings and parsed at coerce time.
    Ranged(Box<FieldType>, Option<String>, Option<String>),
    /// A field that may be null (written as `type?` in the header).
    /// Null is only produced when `config.null_char` is set and the cell
    /// contains exactly that character.  Otherwise the inner type's zero
    /// value is used for empty cells, just as for non-nullable fields.
    Nullable(Box<FieldType>),
    /// A custom regex type (written as `/pattern/` in a `#! TYPE` directive).
    /// Values must match the pattern (RE2 semantics, unicode enabled).
    /// The pattern string is stored as-is for round-trip serialization.
    Regex(String),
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
    NamedTuple(Vec<(String, Value)>),
    /// A null value, produced when `config.null_char` is set and the cell
    /// contains exactly that character.  Only valid for `FieldType::Nullable` fields.
    Null,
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

    pub fn as_named_tuple(&self) -> Result<&[(String, Value)], Error> {
        match self {
            Value::NamedTuple(v) => Ok(v.as_slice()),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "named tuple".into(),
            }),
        }
    }
}

/// Validate that range bound strings are parseable for the given numeric base type.
/// Returns an error if a bound cannot be parsed.
fn validate_range_bounds(
    base_ty: &FieldType,
    min_str: Option<&str>,
    max_str: Option<&str>,
    src: &str,
) -> Result<(), Error> {
    macro_rules! check {
        ($bound:expr, $parse_ty:ty) => {
            if let Some(s) = $bound {
                s.parse::<$parse_ty>().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?} in {:?}", s, src))
                })?;
            }
        };
    }
    match base_ty {
        FieldType::Int8 => {
            check!(min_str, i8);
            check!(max_str, i8);
        }
        FieldType::Int16 => {
            check!(min_str, i16);
            check!(max_str, i16);
        }
        FieldType::Int32 => {
            check!(min_str, i32);
            check!(max_str, i32);
        }
        FieldType::Int64 => {
            check!(min_str, i64);
            check!(max_str, i64);
        }
        FieldType::Int128 => {
            check!(min_str, i128);
            check!(max_str, i128);
        }
        FieldType::UInt => {
            check!(min_str, usize);
            check!(max_str, usize);
        }
        FieldType::UInt8 => {
            check!(min_str, u8);
            check!(max_str, u8);
        }
        FieldType::UInt16 => {
            check!(min_str, u16);
            check!(max_str, u16);
        }
        FieldType::UInt64 => {
            check!(min_str, u64);
            check!(max_str, u64);
        }
        FieldType::UInt128 => {
            check!(min_str, u128);
            check!(max_str, u128);
        }
        FieldType::Float32 => {
            check!(min_str, f32);
            check!(max_str, f32);
        }
        FieldType::Float64 => {
            check!(min_str, f64);
            check!(max_str, f64);
        }
        _ => {}
    }
    Ok(())
}

/// Parse a type expression from the header (no aliases).
pub fn parse_type(src: &str) -> Result<FieldType, Error> {
    parse_type_with_aliases(src, &[], false)
}

/// Parse a type expression, resolving named type aliases.
/// `aliases` is the list of `(name, FieldType)` pairs accumulated so far.
/// `disable_regex_check` suppresses the cross-parser regex compatibility check.
pub fn parse_type_with_aliases(
    src: &str,
    aliases: &[(String, FieldType)],
    disable_regex_check: bool,
) -> Result<FieldType, Error> {
    let s = src.trim();
    parse_type_inner(s, aliases, disable_regex_check)
}

/// Extract an optional field-alias prefix from a tuple element.
/// Returns `(Some(name), rest)` if an alias was found, or `(None, s)` otherwise.
fn extract_field_alias(s: &str) -> (Option<&str>, &str) {
    let mut chars = s.char_indices().peekable();
    let mut end = 0usize;
    while let Some((i, c)) = chars.peek() {
        if c.is_alphanumeric() || *c == '_' {
            end = i + c.len_utf8();
            chars.next();
        } else {
            break;
        }
    }
    if end > 0 {
        if let Some((i, ':')) = chars.next() {
            if i == end {
                return (Some(&s[..end]), &s[end + 1..]);
            }
        }
    }
    (None, s)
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

fn parse_type_inner(s: &str, aliases: &[(String, FieldType)], disable_regex_check: bool) -> Result<FieldType, Error> {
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
        let elem = parse_type_inner(inner, aliases, disable_regex_check)?;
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
        let mut names: Vec<Option<&str>> = Vec::new();
        let mut types: Vec<FieldType> = Vec::new();
        for p in &parts {
            let (name, rest) = extract_field_alias(p.trim());
            names.push(name);
            types.push(parse_type_inner(rest.trim(), aliases, disable_regex_check)?);
        }
        if names.iter().any(|n| n.is_some()) {
            let named = names
                .into_iter()
                .zip(types)
                .map(|(n, t)| (n.unwrap_or("").to_string(), t))
                .collect();
            return Ok(FieldType::NamedTuple(named));
        }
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

    // String enum: string[A, B, C]
    if s.starts_with("string[") && s.ends_with(']') {
        let inner = &s["string[".len()..s.len() - 1];
        if inner.is_empty() {
            return Err(Error::InvalidHeader(
                "string enum must have at least one variant (e.g. string[Red, Green, Blue])".into(),
            ));
        }
        let variants: Vec<std::string::String> =
            inner.split(',').map(|v| v.trim().to_string()).collect();
        if variants.iter().any(|v| v.is_empty()) {
            return Err(Error::InvalidHeader(format!(
                "string enum {:?} contains an empty variant",
                s
            )));
        }
        return Ok(FieldType::StringEnum(variants));
    }

    // Numeric range: int8(-100..100), uint8(0..100), float(0.0..1.0), etc.
    if let Some(paren) = s.find('(') {
        if s.ends_with(')') && !s.starts_with("string") {
            let base_str = &s[..paren];
            let range_inner = &s[paren + 1..s.len() - 1];
            let is_numeric = matches!(
                base_str,
                "int8" | "int16" | "int" | "int32" | "int64" | "int128"
                    | "uint" | "uint8" | "uint16" | "uint64" | "uint128"
                    | "float" | "float32" | "float64"
            );
            if is_numeric {
                if let Some((lo, hi)) = range_inner.split_once("..") {
                    let min_str = if lo.is_empty() {
                        None
                    } else {
                        Some(lo.to_string())
                    };
                    let max_str = if hi.is_empty() {
                        None
                    } else {
                        Some(hi.to_string())
                    };
                    // Validate that bounds parse as numbers (fail early at header parse time)
                    let base_ty = parse_type_inner(base_str, aliases, disable_regex_check)?;
                    validate_range_bounds(&base_ty, min_str.as_deref(), max_str.as_deref(), s)?;
                    return Ok(FieldType::Ranged(Box::new(base_ty), min_str, max_str));
                } else {
                    return Err(Error::InvalidHeader(format!(
                        "numeric range {:?} missing '..': expected 'type(min..max)'",
                        s
                    )));
                }
            }
        }
    }

    // Nullable: `type?` — the `?` is the very last character after the full type expr.
    if s.ends_with('?') {
        let inner = parse_type_inner(&s[..s.len() - 1], aliases, disable_regex_check)?;
        return Ok(FieldType::Nullable(Box::new(inner)));
    }

    // Regex type: `/pattern/` — RE2 semantics, unicode enabled.
    if s.starts_with('/') && s.ends_with('/') && s.len() >= 2 {
        let pattern = &s[1..s.len() - 1];
        Regex::new(pattern).map_err(|e| {
            Error::InvalidHeader(format!("invalid regex {:?}: {}", s, e))
        })?;
        if !disable_regex_check {
            if let Some(reason) = regex_compat_error(pattern) {
                return Err(Error::InvalidHeader(format!(
                    "regex {:?} uses a feature not supported by all parsers: {}",
                    s, reason
                )));
            }
        }
        return Ok(FieldType::Regex(pattern.to_string()));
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
        other => {
            // Check type aliases before giving up.
            if let Some((_, ty)) = aliases.iter().find(|(name, _)| name == other) {
                return Ok(ty.clone());
            }
            Err(Error::UnknownType(other.to_string()))
        }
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
/// `depth` is the index into `config.delimiters` to use for splitting composite types.
/// Starts at 1 for top-level fields (depth 0 is the column delimiter).
/// Both List and Tuple consume one delimiter level each.
pub fn coerce(
    raw: &str,
    field_name: &str,
    ty: &FieldType,
    config: &Config,
    depth: usize,
) -> Result<Value, Error> {
    let delimiters = &config.delimiters;

    // Nullable: check for null_char first; if not null, delegate to inner type.
    if let FieldType::Nullable(inner) = ty {
        if let Some(nc) = config.null_char {
            if raw.trim() == nc.to_string().as_str() {
                return Ok(Value::Null);
            }
        }
        return coerce(raw, field_name, inner, config, depth);
    }

    // StringEnum: validate before the empty-field short-circuit so that
    // empty fields are also checked against the allowed variants.
    if let FieldType::StringEnum(variants) = ty {
        let remaining = &delimiters[depth.min(delimiters.len())..];
        check_no_remaining_delimiters(raw, field_name, remaining, config)?;
        let s = if raw.trim().is_empty() {
            std::string::String::new()
        } else {
            unescape(raw, config)?
        };
        if !variants.iter().any(|v| v == &s) {
            return Err(Error::ConversionError {
                field: field_name.to_string(),
                value: s,
                expected: format!("one of [{}]", variants.join(", ")),
            });
        }
        return Ok(Value::String(s));
    }

    // Ranged types are handled before the empty-field short-circuit so that
    // the zero value of the base type is still validated against the range.
    if let FieldType::Ranged(base_ty, min_str, max_str) = ty {
        let value = if raw.trim().is_empty() {
            zero_value(base_ty)
        } else {
            coerce(raw, field_name, base_ty, config, depth)?
        };
        check_numeric_range(
            &value,
            min_str.as_deref(),
            max_str.as_deref(),
            field_name,
            raw.trim(),
        )?;
        return Ok(value);
    }

    // Use trim only for the early-exit empty check. Primitives receive `raw`
    // directly so that unescape can handle structural trimming itself (needed
    // to correctly preserve `\ ` and `\t` at value boundaries).
    if raw.trim().is_empty() {
        return Ok(zero_value(ty));
    }

    let remaining = &delimiters[depth.min(delimiters.len())..];

    match ty {
        FieldType::String => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            Ok(Value::String(unescape(raw, config)?))
        }
        FieldType::StringBounded(min, max) => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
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
        FieldType::Regex(pattern) => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            // Safety: the pattern was already compiled successfully during header parsing.
            let re = Regex::new(pattern).expect("regex was validated at parse time");
            if !re.is_match(&s) {
                return Err(Error::ConversionError {
                    field: field_name.to_string(),
                    value: s,
                    expected: format!("string matching /{}/", pattern),
                });
            }
            Ok(Value::String(s))
        }
        FieldType::Int8 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_signed_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "int8")?;
            i8::try_from(n).map(Value::Int8).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "int8".into(),
            })
        }
        FieldType::Int16 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_signed_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "int16")?;
            i16::try_from(n).map(Value::Int16).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "int16".into(),
            })
        }
        FieldType::Int32 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_signed_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "int")?;
            i32::try_from(n).map(Value::Int32).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "int".into(),
            })
        }
        FieldType::Int64 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_signed_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "int64")?;
            i64::try_from(n).map(Value::Int64).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "int64".into(),
            })
        }
        FieldType::Int128 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_signed_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "int128")?;
            Ok(Value::Int128(n))
        }
        FieldType::UInt => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_unsigned_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "uint")?;
            usize::try_from(n).map(Value::UInt).map_err(|_| Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: "uint".into(),
                })
        }
        FieldType::UInt8 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_unsigned_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "uint8")?;
            u8::try_from(n).map(Value::UInt8).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "uint8".into(),
            })
        }
        FieldType::UInt16 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_unsigned_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "uint16")?;
            u16::try_from(n).map(Value::UInt16).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "uint16".into(),
            })
        }
        FieldType::UInt64 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_unsigned_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "uint64")?;
            u64::try_from(n).map(Value::UInt64).map_err(|_| Error::ConversionError {
                field: field_name.to_string(),
                value: raw.trim().to_string(),
                expected: "uint64".into(),
            })
        }
        FieldType::UInt128 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let n = parse_unsigned_int(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "uint128")?;
            Ok(Value::UInt128(n))
        }
        FieldType::Float32 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let f = parse_float_val(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "float")?;
            Ok(Value::Float32(f as f32))
        }
        FieldType::Float64 => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
            let f = parse_float_val(&preprocess_numeric(&s, config), config, field_name, raw.trim(), "float64")?;
            Ok(Value::Float64(f))
        }
        FieldType::Bool => {
            check_no_remaining_delimiters(raw, field_name, remaining, config)?;
            let s = unescape(raw, config)?;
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
            let parts = split_on(raw.trim(), delimiters[depth], config);
            parts
                .iter()
                .map(|p| coerce(p, field_name, elem_ty, config, depth + 1))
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
            let parts = split_on(raw.trim(), delimiters[depth], config);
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
                    coerce(raw.trim(), field_name, ty, config, depth + 1)
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Tuple)
        }
        FieldType::NamedTuple(named_types) => {
            if depth >= delimiters.len() {
                return Err(Error::NotEnoughDelimiters {
                    depth,
                    available: delimiters.len(),
                });
            }
            let parts = split_on(raw.trim(), delimiters[depth], config);
            let parts = strip_trailing_empty_strs(&parts);
            if parts.len() > named_types.len() {
                return Err(Error::ConversionError {
                    field: field_name.to_string(),
                    value: raw.trim().to_string(),
                    expected: format!("tuple of {} elements", named_types.len()),
                });
            }
            named_types
                .iter()
                .enumerate()
                .map(|(i, (name, ty))| {
                    let raw = parts.get(i).copied().unwrap_or("");
                    let v = coerce(raw.trim(), field_name, ty, config, depth + 1)?;
                    Ok((name.clone(), v))
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Value::NamedTuple)
        }
        // These are all handled at the top of `coerce` before this match is reached.
        FieldType::Ranged(..) => unreachable!("Ranged handled above"),
        FieldType::StringEnum(..) => unreachable!("StringEnum handled above"),
        FieldType::Nullable(..) => unreachable!("Nullable handled above"),
    }
}

fn check_numeric_range(
    value: &Value,
    min_str: Option<&str>,
    max_str: Option<&str>,
    field_name: &str,
    raw: &str,
) -> Result<(), Error> {
    macro_rules! check_signed {
        ($v:expr, $ty:ty, $type_name:expr) => {{
            let v: i128 = $v as i128;
            if let Some(s) = min_str {
                let min: $ty = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if v < (min as i128) {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("{} in range [{}, {}]", $type_name,
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
            if let Some(s) = max_str {
                let max: $ty = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if v > (max as i128) {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("{} in range [{}, {}]", $type_name,
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
        }};
    }
    macro_rules! check_unsigned {
        ($v:expr, $ty:ty, $type_name:expr) => {{
            let v: u128 = $v as u128;
            if let Some(s) = min_str {
                let min: $ty = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if v < (min as u128) {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("{} in range [{}, {}]", $type_name,
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
            if let Some(s) = max_str {
                let max: $ty = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if v > (max as u128) {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("{} in range [{}, {}]", $type_name,
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
        }};
    }
    macro_rules! check_float {
        ($v:expr, $ty:ty, $type_name:expr) => {{
            let v: f64 = $v as f64;
            if let Some(s) = min_str {
                let min: $ty = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if v < (min as f64) {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("{} in range [{}, {}]", $type_name,
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
            if let Some(s) = max_str {
                let max: $ty = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if v > (max as f64) {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("{} in range [{}, {}]", $type_name,
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
        }};
    }
    match value {
        Value::Int8(v) => check_signed!(*v, i8, "int8"),
        Value::Int16(v) => check_signed!(*v, i16, "int16"),
        Value::Int32(v) => check_signed!(*v, i32, "int"),
        Value::Int64(v) => check_signed!(*v, i64, "int64"),
        Value::Int128(v) => {
            if let Some(s) = min_str {
                let min: i128 = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if *v < min {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("int128 in range [{}, {}]",
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
            if let Some(s) = max_str {
                let max: i128 = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if *v > max {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("int128 in range [{}, {}]",
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
        }
        Value::UInt(v) => check_unsigned!(*v, usize, "uint"),
        Value::UInt8(v) => check_unsigned!(*v, u8, "uint8"),
        Value::UInt16(v) => check_unsigned!(*v, u16, "uint16"),
        Value::UInt64(v) => check_unsigned!(*v, u64, "uint64"),
        Value::UInt128(v) => {
            if let Some(s) = min_str {
                let min: u128 = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if *v < min {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("uint128 in range [{}, {}]",
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
            if let Some(s) = max_str {
                let max: u128 = s.parse().map_err(|_| {
                    Error::InvalidHeader(format!("invalid range bound {:?}", s))
                })?;
                if *v > max {
                    return Err(Error::ConversionError {
                        field: field_name.to_string(),
                        value: raw.to_string(),
                        expected: format!("uint128 in range [{}, {}]",
                            min_str.unwrap_or(""), max_str.unwrap_or("")),
                    });
                }
            }
        }
        Value::Float32(v) => check_float!(*v, f32, "float"),
        Value::Float64(v) => check_float!(*v, f64, "float64"),
        _ => {}
    }
    Ok(())
}

/// Strip numeric_separator and apply parenthetical_negatives to a raw numeric string.
fn preprocess_numeric(s: &str, config: &Config) -> String {
    let s = if let Some(sep) = config.numeric_separator {
        s.replace(sep, "")
    } else {
        s.to_string()
    };
    let s = s.trim().to_string();
    if config.parenthetical_negatives && s.starts_with('(') && s.ends_with(')') {
        format!("-{}", &s[1..s.len() - 1])
    } else {
        s
    }
}

/// Parse a preprocessed numeric string, returning `(is_negative, absolute_value)`.
///
/// Handles radix prefixes (`0b`, `0o`, `0x`), exponential notation (`1e3`),
/// and plain decimal. The `numeric_separator` and `parenthetical_negatives`
/// transformations must already have been applied by `preprocess_numeric`.
fn parse_numeric_abs(
    s: &str,
    config: &Config,
    field_name: &str,
    raw: &str,
    type_name: &str,
) -> Result<(bool, u128), Error> {
    let mk_err = || Error::ConversionError {
        field: field_name.to_string(),
        value: raw.to_string(),
        expected: type_name.to_string(),
    };
    let mk_disabled = |kind: &str| Error::ConversionError {
        field: field_name.to_string(),
        value: raw.to_string(),
        expected: format!("{} ({} numbers are disabled)", type_name, kind),
    };

    let (negative, unsigned_part) = if s.starts_with('-') {
        (true, s[1..].trim_start())
    } else {
        (false, s)
    };

    let up_lower = unsigned_part.to_ascii_lowercase();

    if up_lower.starts_with("0b") {
        if config.disable_binary_numbers { return Err(mk_disabled("binary")); }
        let n = u128::from_str_radix(&unsigned_part[2..], 2).map_err(|_| mk_err())?;
        return Ok((negative, n));
    }
    if up_lower.starts_with("0o") {
        if config.disable_octal_numbers { return Err(mk_disabled("octal")); }
        let n = u128::from_str_radix(&unsigned_part[2..], 8).map_err(|_| mk_err())?;
        return Ok((negative, n));
    }
    if up_lower.starts_with("0x") {
        if config.disable_hex_numbers { return Err(mk_disabled("hex")); }
        let n = u128::from_str_radix(&unsigned_part[2..], 16).map_err(|_| mk_err())?;
        return Ok((negative, n));
    }

    // Exponential notation — 'e'/'E' can't appear in a radix literal, so safe to check here
    if s.contains('e') || s.contains('E') {
        if config.disable_exponential_numbers { return Err(mk_disabled("exponential")); }
        let f: f64 = s.parse().map_err(|_| mk_err())?;
        if f.fract() != 0.0 {
            return Err(Error::ConversionError {
                field: field_name.to_string(),
                value: raw.to_string(),
                expected: format!("{} (exponential value must be a whole number)", type_name),
            });
        }
        let is_neg = f < 0.0;
        let abs = f.abs();
        if abs > u128::MAX as f64 { return Err(mk_err()); }
        return Ok((is_neg, abs as u128));
    }

    // Plain decimal: parse the unsigned part so we can handle i128::MIN correctly
    let n = unsigned_part.parse::<u128>().map_err(|_| mk_err())?;
    Ok((negative, n))
}

fn parse_signed_int(
    s: &str,
    config: &Config,
    field_name: &str,
    raw: &str,
    type_name: &str,
) -> Result<i128, Error> {
    let (negative, abs) = parse_numeric_abs(s, config, field_name, raw, type_name)?;
    if negative {
        // abs may equal 2^127 (i128::MIN), which overflows i128::MAX + 1 check
        if abs > (i128::MAX as u128) + 1 {
            return Err(Error::ConversionError {
                field: field_name.to_string(),
                value: raw.to_string(),
                expected: type_name.to_string(),
            });
        }
        Ok((abs as i128).wrapping_neg())
    } else {
        if abs > i128::MAX as u128 {
            return Err(Error::ConversionError {
                field: field_name.to_string(),
                value: raw.to_string(),
                expected: type_name.to_string(),
            });
        }
        Ok(abs as i128)
    }
}

fn parse_unsigned_int(
    s: &str,
    config: &Config,
    field_name: &str,
    raw: &str,
    type_name: &str,
) -> Result<u128, Error> {
    let (negative, abs) = parse_numeric_abs(s, config, field_name, raw, type_name)?;
    if negative {
        return Err(Error::ConversionError {
            field: field_name.to_string(),
            value: raw.to_string(),
            expected: type_name.to_string(),
        });
    }
    Ok(abs)
}

/// Parse a preprocessed numeric string as f64, handling decimal_separator and
/// exponential disable.
fn parse_float_val(
    s: &str,
    config: &Config,
    field_name: &str,
    raw: &str,
    type_name: &str,
) -> Result<f64, Error> {
    let mk_err = || Error::ConversionError {
        field: field_name.to_string(),
        value: raw.to_string(),
        expected: type_name.to_string(),
    };

    if config.disable_exponential_numbers && (s.contains('e') || s.contains('E')) {
        return Err(Error::ConversionError {
            field: field_name.to_string(),
            value: raw.to_string(),
            expected: format!("{} (exponential notation is disabled)", type_name),
        });
    }

    // Apply parenthetical negatives (already done by preprocess_numeric, but
    // decimal_separator normalization must happen after stripping the separator).
    let normalized = if config.decimal_separator != '.' {
        s.replace(config.decimal_separator, ".")
    } else {
        s.to_string()
    };

    normalized.parse::<f64>().map_err(|_| mk_err())
}

fn zero_value(ty: &FieldType) -> Value {
    match ty {
        FieldType::String => Value::String(String::new()),
        FieldType::StringBounded(_, _) => Value::String(String::new()),
        FieldType::StringEnum(_) => unreachable!("StringEnum empty case handled in coerce"),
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
        FieldType::NamedTuple(named) => Value::NamedTuple(
            named.iter().map(|(n, t)| (n.clone(), zero_value(t))).collect(),
        ),
        FieldType::Ranged(base_ty, ..) => zero_value(base_ty),
        // Nullable fields use their inner type's zero value when no null_char is present.
        FieldType::Nullable(inner) => zero_value(inner),
        FieldType::Regex(_) => Value::String(String::new()),
    }
}

/// Returns `Some(description)` if `pattern` uses a Rust-regex feature that is
/// not supported by all parsers (e.g. JavaScript's `/pattern/v`).
///
/// The check is best-effort: patterns that pass are very likely portable;
/// patterns that fail definitely are not.
fn regex_compat_error(pattern: &str) -> Option<String> {
    let chars: Vec<char> = pattern.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        match chars[i] {
            // Escape sequences -----------------------------------------------
            '\\' if i + 1 < len => {
                match chars[i + 1] {
                    'A' => return Some(r"\A start-of-string anchor (use ^ instead)".into()),
                    'z' => return Some(r"\z end-of-string anchor (use $ instead)".into()),
                    'Z' => return Some(r"\Z end-of-string anchor".into()),
                    _ => {}
                }
                i += 2;
                continue;
            }
            // Group constructs starting with (? ------------------------------
            '(' if i + 1 < len && chars[i + 1] == '?' => {
                if i + 2 < len {
                    match chars[i + 2] {
                        // (?P<name>...) — Rust named group; JS uses (?<name>...)
                        'P' if i + 3 < len && chars[i + 3] == '<' => {
                            return Some("(?P<name>...) Rust-style named group (use (?<name>...) instead)".into());
                        }
                        // (?P=name) — Rust named backreference
                        'P' if i + 3 < len && chars[i + 3] == '=' => {
                            return Some("(?P=name) Rust-style named backreference".into());
                        }
                        // (?#...) — inline comment
                        '#' => return Some("(?#...) inline comment".into()),
                        // (?flags) or (?flags:...) — inline flag modifiers
                        c if is_regex_flag(c) || c == '-' => {
                            // Collect the flag string up to ')' or ':'
                            let j = i + 2;
                            let mut k = j;
                            while k < len && (is_regex_flag(chars[k]) || chars[k] == '-') {
                                k += 1;
                            }
                            let flags: String = chars[j..k].iter().collect();
                            if k < len {
                                if chars[k] == ')' {
                                    // Standalone (?flags) — not supported outside Rust
                                    return Some(format!(
                                        "(?{}) standalone inline flag modifier",
                                        flags
                                    ));
                                }
                                // (?flags:...) — x/U/u flags are Rust-only
                                if chars[k] == ':' && flags.chars().any(|c| matches!(c, 'x' | 'U' | 'u')) {
                                    return Some(format!(
                                        "(?{}:...) inline flag not supported by all parsers",
                                        flags
                                    ));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                i += 1;
                continue;
            }
            // Character classes — scan for POSIX classes and ~~ operator -----
            '[' => {
                i += 1;
                // Skip negation and a literal ] at the start of the class
                if i < len && chars[i] == '^' { i += 1; }
                if i < len && chars[i] == ']' { i += 1; }

                // depth > 0 means we're inside a nested [...] (JS v-flag style)
                let mut depth: usize = 1;
                while i < len && depth > 0 {
                    match chars[i] {
                        '\\' if i + 1 < len => { i += 2; continue; }
                        '[' => {
                            // Check for POSIX class [: immediately after [
                            if i + 1 < len && chars[i + 1] == ':' {
                                return Some("[[:posix:]] POSIX character class".into());
                            }
                            depth += 1;
                        }
                        ']' => { depth -= 1; }
                        '~' if i + 1 < len && chars[i + 1] == '~' => {
                            return Some("[A~~B] symmetric difference set operator (Rust-only)".into());
                        }
                        _ => {}
                    }
                    i += 1;
                }
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn is_regex_flag(c: char) -> bool {
    matches!(c, 'i' | 'm' | 's' | 'x' | 'u' | 'U' | 'R')
}

fn strip_trailing_empty_strs<'a>(parts: &'a [&'a str]) -> &'a [&'a str] {
    let mut end = parts.len();
    while end > 0 && parts[end - 1].trim().is_empty() {
        end -= 1;
    }
    &parts[..end]
}
