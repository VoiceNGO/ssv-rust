use crate::{
    config::Config,
    escape::escape_value,
    traits::ToRow,
    types::{FieldType, Value},
};

/// Serialize a `(Vec<T>, Config)` pair to an SSV string.
/// Writes a `#! DELIMITERS` line first, then the header, then one row per line.
pub fn serialize_rows<T: ToRow>(rows: &[T], config: &Config) -> String {
    let delimiters = &config.delimiters;
    let col_sep = format!(" {} ", delimiters[0]);

    // #! ESCAPE_CHARACTER line (only when non-default)
    let mut out = if config.escape_char != '\\' {
        format!("#! ESCAPE_CHARACTER {}\n", config.escape_char)
    } else {
        String::new()
    };

    // #! DELIMITERS line
    let delim_line: String = delimiters
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    out.push_str(&format!("#! DELIMITERS {}\n", delim_line));

    // Header line — prefer the preserved raw annotations from Config so that
    // defaults, nullable markers, and any other annotations round-trip exactly.
    let header_line: String = if !config.header.is_empty() {
        config
            .header
            .iter()
            .map(|(name, annotation)| format!("{}:{}", name, annotation))
            .collect::<Vec<_>>()
            .join(&col_sep)
    } else {
        T::ssv_header()
            .iter()
            .map(|(name, ty)| format!("{}:{}", name, type_to_str(ty)))
            .collect::<Vec<_>>()
            .join(&col_sep)
    };
    out.push_str(&header_line);
    out.push('\n');

    // Data rows; depth=1 because delimiters[0] is used for columns here
    for row in rows {
        let values = row.to_row();
        let field_strs: Vec<String> = values
            .iter()
            .map(|v| value_to_str(v, config, 1))
            .collect();
        out.push_str(&field_strs.join(&col_sep));
        out.push('\n');
    }

    out
}

fn type_to_str(ty: &FieldType) -> String {
    match ty {
        FieldType::String => "string".into(),
        FieldType::StringEnum(variants) => format!("string[{}]", variants.join(", ")),
        FieldType::StringBounded(min, max) => match (min, max) {
            (Some(n), Some(m)) if n == m => format!("string({})", n),
            (Some(n), Some(m)) => format!("string({}..{})", n, m),
            (Some(n), None) => format!("string({}..)", n),
            (None, Some(m)) => format!("string(..{})", m),
            (None, None) => "string".into(),
        },
        FieldType::Int8 => "int8".into(),
        FieldType::Int16 => "int16".into(),
        FieldType::Int32 => "int".into(),
        FieldType::Int64 => "int64".into(),
        FieldType::Int128 => "int128".into(),
        FieldType::UInt => "uint".into(),
        FieldType::UInt8 => "uint8".into(),
        FieldType::UInt16 => "uint16".into(),
        FieldType::UInt64 => "uint64".into(),
        FieldType::UInt128 => "uint128".into(),
        FieldType::Float32 => "float".into(),
        FieldType::Float64 => "float64".into(),
        FieldType::Bool => "bool".into(),
        FieldType::List(inner) => format!("{}[]", type_to_str(inner)),
        FieldType::Tuple(elems) => {
            let inner = elems.iter().map(type_to_str).collect::<Vec<_>>().join(", ");
            format!("[{}]", inner)
        }
        FieldType::NamedTuple(named) => {
            let inner = named
                .iter()
                .map(|(n, t)| {
                    if n.is_empty() {
                        type_to_str(t)
                    } else {
                        format!("{}:{}", n, type_to_str(t))
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{}]", inner)
        }
        FieldType::Ranged(base_ty, min_str, max_str) => {
            let base = type_to_str(base_ty);
            let lo = min_str.as_deref().unwrap_or("");
            let hi = max_str.as_deref().unwrap_or("");
            format!("{}({}..{})", base, lo, hi)
        }
        FieldType::Nullable(inner) => format!("{}?", type_to_str(inner)),
    }
}

/// Serialize a value. `depth` mirrors the coerce depth: `config.delimiters[depth]`
/// is the separator to use for List/Tuple elements at this level.
fn value_to_str(v: &Value, config: &Config, depth: usize) -> String {
    let delimiters = &config.delimiters;
    match v {
        Value::String(s) => escape_value(s, config),
        Value::Int8(n) => n.to_string(),
        Value::Int16(n) => n.to_string(),
        Value::Int32(n) => n.to_string(),
        Value::Int64(n) => n.to_string(),
        Value::Int128(n) => n.to_string(),
        Value::UInt(n) => n.to_string(),
        Value::UInt8(n) => n.to_string(),
        Value::UInt16(n) => n.to_string(),
        Value::UInt64(n) => n.to_string(),
        Value::UInt128(n) => n.to_string(),
        Value::Float32(f) => format_float(*f),
        Value::Float64(f) => format_float_64(*f),
        Value::Bool(b) => {
            if *b {
                "true".into()
            } else {
                "false".into()
            }
        }
        Value::List(items) => {
            let sep = delimiters[depth].to_string();
            items
                .iter()
                .map(|item| value_to_str(item, config, depth + 1))
                .collect::<Vec<_>>()
                .join(&sep)
        }
        Value::Tuple(items) => {
            let sep = delimiters[depth].to_string();
            items
                .iter()
                .map(|item| value_to_str(item, config, depth + 1))
                .collect::<Vec<_>>()
                .join(&sep)
        }
        Value::NamedTuple(items) => {
            let sep = delimiters[depth].to_string();
            items
                .iter()
                .map(|(_, v)| value_to_str(v, config, depth + 1))
                .collect::<Vec<_>>()
                .join(&sep)
        }
        // Null is serialized as an empty string; the null_char is a parsing
        // concept and the field's default (stored in Config::header) ensures
        // the header round-trips correctly.
        Value::Null => String::new(),
    }
}

fn format_float(f: f32) -> String {
    let s = format!("{}", f);
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s
    } else {
        format!("{}.0", s)
    }
}

fn format_float_64(f: f64) -> String {
    let s = format!("{}", f);
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s
    } else {
        format!("{}.0", s)
    }
}
