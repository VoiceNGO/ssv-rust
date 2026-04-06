/// Tests for ESCAPE_CHARACTER and DISABLE-MARKDOWN-SUPPORT parser directives.

use ssv::{from_str, to_string, Config, Tables};
use ssv::types::Value;
use ssv::traits::FromRow;
use ssv::error::Error;

// ── Helpers ───────────────────────────────────────────────────────────────────

#[derive(Debug, PartialEq)]
struct Row {
    label: String,
}

impl FromRow for Row {
    fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
        let mut label = String::new();
        for (k, v) in fields {
            if *k == "label" {
                label = <String as ssv::SsvType>::from_value(v.clone())?;
            }
        }
        Ok(Row { label })
    }
}

#[derive(Debug, PartialEq, ssv::FromRow, ssv::ToRow)]
struct LabelRow {
    label: String,
}

#[derive(Debug, PartialEq)]
struct IntRow {
    n: i32,
}

impl FromRow for IntRow {
    fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
        let mut n = 0i32;
        for (k, v) in fields {
            if *k == "n" {
                n = <i32 as ssv::SsvType>::from_value(v.clone())?;
            }
        }
        Ok(IntRow { n })
    }
}

// ── ESCAPE_CHARACTER ──────────────────────────────────────────────────────────

#[test]
fn custom_escape_char_set_in_config() {
    let src = "#! ESCAPE_CHARACTER ^\nlabel:string\nhello";
    let (_, config): (Vec<Row>, Config) = from_str(src).unwrap().into_first();
    assert_eq!(config.escape_char, '^');
}

#[test]
fn custom_escape_char_escapes_delimiter() {
    // With `^` as escape char, `^|` should produce a literal `|` in a string field.
    let src = "#! ESCAPE_CHARACTER ^\nlabel:string\nhello^|world";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].label, "hello|world");
}

#[test]
fn custom_escape_char_escapes_itself() {
    let src = "#! ESCAPE_CHARACTER ^\nlabel:string\nhello^^world";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].label, "hello^world");
}

#[test]
fn custom_escape_char_newline() {
    let src = "#! ESCAPE_CHARACTER ^\nlabel:string\nhello^nworld";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].label, "hello\nworld");
}

#[test]
fn custom_escape_char_hash() {
    let src = "#! ESCAPE_CHARACTER ^\nlabel:string\nhello^#world";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].label, "hello#world");
}

#[test]
fn default_backslash_still_works_without_directive() {
    let src = "label:string\nhello\\|world";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].label, "hello|world");
}

#[test]
fn custom_escape_char_unknown_sequence_is_error() {
    // `^z` is not a valid escape sequence.
    let src = "#! ESCAPE_CHARACTER ^\nlabel:string\nhello^zworld";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn escape_char_conflicts_with_delimiter_escape_first() {
    // ESCAPE_CHARACTER declared before DELIMITERS: delimiter must not equal escape char.
    let src = "#! ESCAPE_CHARACTER ^\n#! DELIMITERS | ^\nlabel:string\nhello";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn escape_char_conflicts_with_delimiter_delimiters_first() {
    // DELIMITERS declared before ESCAPE_CHARACTER: escape char must not equal any delimiter.
    let src = "#! DELIMITERS | ^\n#! ESCAPE_CHARACTER ^\nlabel:string\nhello";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn escape_char_conflicts_with_default_delimiter() {
    // Default delimiter is `|`; setting escape char to `|` must be rejected
    // even without an explicit DELIMITERS line.
    let src = "#! ESCAPE_CHARACTER |\nlabel:string\nhello";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn escape_char_alphanumeric_is_error() {
    let src = "#! ESCAPE_CHARACTER a\nlabel:string\nhello";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn custom_escape_char_round_trips() {
    let src = "#! ESCAPE_CHARACTER ^\n#! DELIMITERS | ;\nlabel:string\nhello^|world\n";
    let (rows, config): (Vec<LabelRow>, Config) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].label, "hello|world");
    // Serializer should emit #! ESCAPE_CHARACTER ^ before the DELIMITERS line.
    let out = to_string(&Tables::single(rows, config)).unwrap();
    assert!(out.starts_with("#! ESCAPE_CHARACTER ^\n"), "output: {}", out);
    // Re-parse the serialized output and verify round-trip.
    let (rows2, _): (Vec<LabelRow>, Config) = from_str(&out).unwrap().into_first();
    assert_eq!(rows2[0].label, "hello|world");
}

#[test]
fn default_escape_char_not_emitted_in_serialized_output() {
    let src = "label:string\nhello";
    let (rows, config): (Vec<LabelRow>, Config) = from_str(src).unwrap().into_first();
    let out = to_string(&Tables::single(rows, config)).unwrap();
    assert!(!out.contains("ESCAPE_CHARACTER"), "unexpected ESCAPE_CHARACTER in: {}", out);
}

// ── DISABLE-MARKDOWN-SUPPORT ──────────────────────────────────────────────────

#[test]
fn markdown_separator_skipped_by_default() {
    let src = "n:int\n| --- |\n42";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].n, 42);
}

#[test]
fn disable_markdown_support_makes_separator_a_data_error() {
    // With markdown support disabled, `| --- |` is a real data row; the `-` can't
    // be parsed as an int, so parsing should fail.
    let src = "#! DISABLE-MARKDOWN-SUPPORT\nn:int\n| --- |\n42";
    let result: Result<(Vec<IntRow>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn disable_markdown_support_set_in_config() {
    let src = "#! DISABLE-MARKDOWN-SUPPORT\nn:int\n42";
    let (_, config): (Vec<IntRow>, Config) = from_str(src).unwrap().into_first();
    assert!(config.disable_markdown_support);
}

#[test]
fn disable_markdown_support_default_is_false() {
    let src = "n:int\n42";
    let (_, config): (Vec<IntRow>, Config) = from_str(src).unwrap().into_first();
    assert!(!config.disable_markdown_support);
}
