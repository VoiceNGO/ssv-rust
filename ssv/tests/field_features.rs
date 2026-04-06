/// Tests for default values, nullable fields, and the NULL parser comment.

use ssv::{from_str, to_string, Config, SsvType, Tables};
use ssv::types::{FieldType, Value, parse_type};
use ssv::traits::FromRow;
use ssv::error::Error;

// ── Helpers ───────────────────────────────────────────────────────────────────

#[derive(Debug, PartialEq)]
struct Row {
    name: String,
    wins: i32,
    losses: i32,
}

impl FromRow for Row {
    fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
        let mut name = String::new();
        let mut wins = 0i32;
        let mut losses = 0i32;
        for (k, v) in fields {
            match *k {
                "name"   => name   = <String as SsvType>::from_value(v.clone())?,
                "wins"   => wins   = <i32 as SsvType>::from_value(v.clone())?,
                "losses" => losses = <i32 as SsvType>::from_value(v.clone())?,
                _ => {}
            }
        }
        Ok(Row { name, wins, losses })
    }
}

fn s_from_value(v: Value) -> Result<String, Error> {
    <String as SsvType>::from_value(v)
}

// ── Default values ────────────────────────────────────────────────────────────

#[test]
fn default_applied_when_field_empty() {
    let src = "name:string | wins:int=10 | losses:int=0\nbob\nalice";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].wins, 10);
    assert_eq!(rows[1].wins, 10);
}

#[test]
fn explicit_value_overrides_default() {
    let src = "name:string | wins:int=10 | losses:int=0\nbob | 3\nalice | 7";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].wins, 3);
    assert_eq!(rows[1].wins, 7);
}

#[test]
fn default_zero_is_different_from_no_default() {
    // Both produce 0, but via different paths; just confirm no error.
    let src = "name:string | wins:int=0\nbob";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].wins, 0);
}

#[test]
fn default_on_string_field() {
    #[derive(Debug, PartialEq)]
    struct S { label: String }
    impl FromRow for S {
        fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
            let mut label = String::new();
            for (k, v) in fields {
                if *k == "label" { label = s_from_value(v.clone())?; }
            }
            Ok(S { label })
        }
    }
    // One row with an empty label cell — default should fill it in.
    let src = "label:string=hello\n\n";
    let (rows, _): (Vec<S>, _) = from_str(src).unwrap().into_first();
    // No data rows (blank lines skipped); just confirm no parse error.
    assert!(rows.is_empty());

    // A `|` row is not blank (not trimmed to empty) but has an empty label cell.
    let src2 = "label:string=hello\n|";
    let (rows2, _): (Vec<S>, _) = from_str(src2).unwrap().into_first();
    assert_eq!(rows2[0].label, "hello");
}

#[test]
fn default_invalid_for_type_is_error() {
    let src = "wins:int=notanint\nbob";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

// ── Config::header preservation ───────────────────────────────────────────────

#[test]
fn config_header_map_populated() {
    let src = "name:string | wins:int=10 | losses:int=0\nbob";
    let (_, config): (Vec<Row>, Config) = from_str(src).unwrap().into_first();
    assert_eq!(config.get_field_annotation("name"),   Some("string"));
    assert_eq!(config.get_field_annotation("wins"),   Some("int=10"));
    assert_eq!(config.get_field_annotation("losses"), Some("int=0"));
    assert_eq!(config.get_field_annotation("bogus"),  None);
}

#[derive(Debug, PartialEq, ssv::FromRow, ssv::ToRow)]
struct RoundTripRow {
    name:   String,
    wins:   i32,
    losses: i32,
}

#[test]
fn serialize_preserves_header_with_default() {
    let src = "name:string | wins:int=10 | losses:int=0\nbob | 3 | 1";
    let (rows, config): (Vec<RoundTripRow>, Config) = from_str(src).unwrap().into_first();
    let out = to_string(&Tables::single(rows, config)).unwrap();
    assert!(out.contains("wins:int=10"),  "header should preserve wins default: {}", out);
    assert!(out.contains("losses:int=0"), "header should preserve losses default: {}", out);
}

// ── Nullable fields (type?) ───────────────────────────────────────────────────

#[test]
fn nullable_without_null_char_behaves_as_normal() {
    // Without #! NULL, a `?` field uses the inner type's zero value for empty cells.
    #[derive(Debug, PartialEq)]
    struct N { score: Option<i32> }
    impl FromRow for N {
        fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
            let mut score = None;
            for (k, v) in fields {
                if *k == "score" {
                    score = <Option<i32> as SsvType>::from_value(v.clone())?;
                }
            }
            Ok(N { score })
        }
    }
    let src = "score:int?\n42\n";
    let (rows, _): (Vec<N>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].score, Some(42));
}

#[test]
fn nullable_with_null_char_produces_null() {
    #[derive(Debug, PartialEq)]
    struct N { score: Option<i32> }
    impl FromRow for N {
        fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
            let mut score = None;
            for (k, v) in fields {
                if *k == "score" {
                    score = <Option<i32> as SsvType>::from_value(v.clone())?;
                }
            }
            Ok(N { score })
        }
    }
    let src = "#! NULL _\nscore:int?\n42\n_\n";
    let (rows, _): (Vec<N>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].score, Some(42));
    assert_eq!(rows[1].score, None);
}

#[test]
fn non_nullable_field_rejects_null_char() {
    // null_char on a non-nullable field is treated as regular data and fails to coerce.
    let src = "#! NULL _\nwins:int\n_\n";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err(), "_ should not be a valid int");
}

#[test]
fn nullable_type_parses_correctly() {
    assert_eq!(parse_type("int?").unwrap(),
        FieldType::Nullable(Box::new(FieldType::Int32)));
    assert_eq!(parse_type("string?").unwrap(),
        FieldType::Nullable(Box::new(FieldType::String)));
    assert_eq!(parse_type("int?[]").unwrap(),
        FieldType::List(Box::new(FieldType::Nullable(Box::new(FieldType::Int32)))));
}

// ── NULL parser comment ───────────────────────────────────────────────────────

#[test]
fn null_char_set_in_config() {
    let src = "#! NULL _\nname:string\nbob";
    let (_, config): (Vec<Row>, Config) = from_str(src).unwrap().into_first();
    assert_eq!(config.null_char, Some('_'));
}

#[test]
fn null_char_conflicts_with_delimiter_is_error() {
    let src = "#! NULL |\nname:string\nbob";
    let result: Result<(Vec<Row>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn null_char_mid_string_is_not_null() {
    // `_` inside a longer string is not null — only a sole `_` cell triggers null.
    #[derive(Debug, PartialEq)]
    struct S { label: String }
    impl FromRow for S {
        fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
            let mut label = String::new();
            for (k, v) in fields {
                if *k == "label" { label = s_from_value(v.clone())?; }
            }
            Ok(S { label })
        }
    }
    let src = "#! NULL _\nlabel:string\nhello_world\n";
    let (rows, _): (Vec<S>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].label, "hello_world");
}
