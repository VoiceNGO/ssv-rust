use crate::{
    config::Config,
    escape::escape_value,
    tables::Tables,
    traits::ToRow,
    types::{FieldType, Value},
};

// ── Public API ────────────────────────────────────────────────────────────────

/// Serialize a [`Tables<T>`] to an SSV string.
///
/// For multi-table documents each table is preceded by a `#! TABLE [name]`
/// marker (the first table only gets one if it is named).  Config directives
/// are only emitted when they differ from the previous table's config, so a
/// shared setting is not repeated across every table.
///
/// In isolated-tables mode every table is self-contained: each table emits all
/// of its own directives regardless of what the previous table declared.
///
/// Preserved comments (bare `#` lines and blank lines collected during parsing)
/// are re-emitted in their original positions: `pre_comments` before the table
/// header, `inline_comments` before their associated data rows, and
/// `trailing_comments` (plus any inline comments whose row no longer exists)
/// after the last row.
pub fn serialize_tables<T: ToRow>(tables: &Tables<T>) -> String {
    let mut out = String::new();
    let n = tables.tables.len();

    for (i, table) in tables.tables.iter().enumerate() {
        let baseline = if table.config.isolated_tables {
            // Isolated mode: every table is self-contained.
            Config::default()
        } else if i == 0 {
            Config::default()
        } else {
            tables.tables[i - 1].config.clone()
        };
        let is_first = i == 0;

        // Pre-table comments (before the TABLE marker and directives).
        for c in &table.pre_comments {
            emit_comment_line(&mut out, c);
        }

        // TABLE marker
        if n > 1 || table.name.is_some() {
            match &table.name {
                Some(name) => out.push_str(&format!("#! TABLE {}\n", name)),
                None => {
                    if !is_first {
                        out.push_str("#! TABLE\n");
                    }
                }
            }
        }

        out.push_str(&emit_directives(&table.config, &baseline, is_first));
        out.push_str(&serialize_table_body(
            &table.rows,
            &table.config,
            &table.inline_comments,
            &table.trailing_comments,
        ));
    }

    out
}

// ── Internal helpers ──────────────────────────────────────────────────────────

/// Emit a single preserved comment or blank line.
fn emit_comment_line(out: &mut String, line: &str) {
    if line.is_empty() {
        out.push('\n');
    } else {
        out.push_str(line);
        out.push('\n');
    }
}

/// Emit only the config directives that differ from `baseline`.
/// `is_first` causes `#! DELIMITERS` to always be emitted (file should be
/// self-describing) and `#! ISOLATED_TABLES` to be emitted when set.
fn emit_directives(config: &Config, baseline: &Config, is_first: bool) -> String {
    let mut out = String::new();

    // ISOLATED_TABLES: emit once, on the first table, when enabled.
    if is_first && config.isolated_tables {
        out.push_str("#! ISOLATED_TABLES\n");
    }

    // ESCAPE_CHARACTER: emit if non-default (comparing against baseline).
    if config.escape_char != baseline.escape_char {
        out.push_str(&format!("#! ESCAPE_CHARACTER {}\n", config.escape_char));
    }

    // DELIMITERS: always on the first table, always in isolated mode (each table
    // is self-contained), and whenever changed from the previous table.
    if is_first || config.isolated_tables || config.delimiters != baseline.delimiters {
        let delim_line: String = config
            .delimiters
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        out.push_str(&format!("#! DELIMITERS {}\n", delim_line));
    }

    // Boolean disable flags — emit both the enable and disable forms.
    if config.disable_binary_numbers != baseline.disable_binary_numbers {
        if config.disable_binary_numbers {
            out.push_str("#! DISABLE_BINARY_NUMBERS\n");
        } else {
            out.push_str("#! DISABLE_BINARY_NUMBERS 0\n");
        }
    }
    if config.disable_octal_numbers != baseline.disable_octal_numbers {
        if config.disable_octal_numbers {
            out.push_str("#! DISABLE_OCTAL_NUMBERS\n");
        } else {
            out.push_str("#! DISABLE_OCTAL_NUMBERS 0\n");
        }
    }
    if config.disable_hex_numbers != baseline.disable_hex_numbers {
        if config.disable_hex_numbers {
            out.push_str("#! DISABLE_HEX_NUMBERS\n");
        } else {
            out.push_str("#! DISABLE_HEX_NUMBERS 0\n");
        }
    }
    if config.disable_exponential_numbers != baseline.disable_exponential_numbers {
        if config.disable_exponential_numbers {
            out.push_str("#! DISABLE_EXPONENTIAL_NUMBERS\n");
        } else {
            out.push_str("#! DISABLE_EXPONENTIAL_NUMBERS 0\n");
        }
    }
    if config.disable_regex_check != baseline.disable_regex_check {
        if config.disable_regex_check {
            out.push_str("#! DISABLE_REGEX_CHECK\n");
        } else {
            out.push_str("#! DISABLE_REGEX_CHECK 0\n");
        }
    }
    if config.parenthetical_negatives && !baseline.parenthetical_negatives {
        out.push_str("#! PARENTHETICAL_NEGATIVES\n");
    }
    if config.disable_markdown_support && !baseline.disable_markdown_support {
        out.push_str("#! DISABLE-MARKDOWN-SUPPORT\n");
    }

    // Value settings.
    if config.decimal_separator != baseline.decimal_separator {
        out.push_str(&format!("#! DECIMAL_SEPARATOR {}\n", config.decimal_separator));
    }
    if config.numeric_separator != baseline.numeric_separator {
        if let Some(ns) = config.numeric_separator {
            out.push_str(&format!("#! NUMERIC_SEPARATOR {}\n", ns));
        }
    }
    if config.null_char != baseline.null_char {
        if let Some(nc) = config.null_char {
            out.push_str(&format!("#! NULL {}\n", nc));
        }
    }

    // Type aliases: only emit aliases not already in baseline.
    for (name, ty) in &config.type_aliases {
        if !baseline.type_aliases.iter().any(|(n, _)| n == name) {
            out.push_str(&format!("#! TYPE {} = {}\n", name, type_to_str(ty)));
        }
    }

    out
}

/// Serialize header + data rows for one table, interleaving preserved comments.
fn serialize_table_body<T: ToRow>(
    rows: &[T],
    config: &Config,
    inline_comments: &std::collections::BTreeMap<usize, Vec<String>>,
    trailing_comments: &[String],
) -> String {
    let col_sep = format!(" {} ", config.delimiters[0]);
    let mut out = String::new();

    // Header line.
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

    // Data rows, with preserved inline comments before each row.
    for (row_idx, row) in rows.iter().enumerate() {
        if let Some(comments) = inline_comments.get(&row_idx) {
            for c in comments {
                emit_comment_line(&mut out, c);
            }
        }

        let values = row.to_row();
        let field_strs: Vec<String> = values.iter().map(|v| value_to_str(v, config, 1)).collect();
        out.push_str(&field_strs.join(&col_sep));
        out.push('\n');
    }

    // Leftover inline comments whose row index is beyond the current row count
    // (e.g. rows were deleted after parsing).
    let n_rows = rows.len();
    for (&key, comments) in inline_comments.iter() {
        if key >= n_rows {
            for c in comments {
                emit_comment_line(&mut out, c);
            }
        }
    }

    // Trailing comments (after the last data row).
    for c in trailing_comments {
        emit_comment_line(&mut out, c);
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
        FieldType::Regex(pattern) => format!("/{}/", pattern),
    }
}

/// Serialize a value.  `depth` mirrors the coerce depth: `config.delimiters[depth]`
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
        Value::Bool(b) => if *b { "true".into() } else { "false".into() },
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
        Value::Null => String::new(),
    }
}

fn format_float(f: f32) -> String {
    let s = format!("{}", f);
    if s.contains('.') || s.contains('e') || s.contains('E') { s } else { format!("{}.0", s) }
}

fn format_float_64(f: f64) -> String {
    let s = format!("{}", f);
    if s.contains('.') || s.contains('e') || s.contains('E') { s } else { format!("{}.0", s) }
}
