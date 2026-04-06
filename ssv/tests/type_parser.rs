/// Edge-case tests for the type-expression parser.
use ssv::types::{FieldType, parse_type};
use ssv::{from_str, Error, FromRow, ToRow};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn ok(s: &str) -> FieldType {
    parse_type(s).unwrap_or_else(|e| panic!("expected Ok for {:?}, got {:?}", s, e))
}

fn err(s: &str) {
    parse_type(s).unwrap_err();
}

// ── Primitives ────────────────────────────────────────────────────────────────

#[test]
fn primitives() {
    assert_eq!(ok("string"), FieldType::String);
    assert_eq!(ok("int"), FieldType::Int32);
    assert_eq!(ok("float"), FieldType::Float32);
    assert_eq!(ok("bool"), FieldType::Bool);
}

#[test]
fn primitive_with_surrounding_whitespace() {
    assert_eq!(ok("  int  "), FieldType::Int32);
    assert_eq!(ok("\tstring\t"), FieldType::String);
}

// ── Lists ─────────────────────────────────────────────────────────────────────

#[test]
fn list_depth_1() {
    assert_eq!(ok("int[]"), FieldType::List(Box::new(FieldType::Int32)));
}

#[test]
fn list_depth_2() {
    assert_eq!(
        ok("int[][]"),
        FieldType::List(Box::new(FieldType::List(Box::new(FieldType::Int32))))
    );
}

#[test]
fn list_depth_3() {
    assert_eq!(
        ok("bool[][][]"),
        FieldType::List(Box::new(FieldType::List(Box::new(FieldType::List(
            Box::new(FieldType::Bool)
        )))))
    );
}

// ── Tuples ────────────────────────────────────────────────────────────────────

#[test]
fn tuple_basic() {
    assert_eq!(
        ok("[string, int]"),
        FieldType::Tuple(vec![FieldType::String, FieldType::Int32])
    );
}

#[test]
fn tuple_single_element() {
    assert_eq!(ok("[int]"), FieldType::Tuple(vec![FieldType::Int32]));
}

#[test]
fn tuple_four_elements() {
    assert_eq!(
        ok("[string, int, float, bool]"),
        FieldType::Tuple(vec![
            FieldType::String,
            FieldType::Int32,
            FieldType::Float32,
            FieldType::Bool
        ])
    );
}

#[test]
fn tuple_whitespace_ignored() {
    assert_eq!(
        ok("[  string  ,  int  ]"),
        FieldType::Tuple(vec![FieldType::String, FieldType::Int32])
    );
}

// ── Nested type expressions ───────────────────────────────────────────────────

#[test]
fn list_of_tuples() {
    assert_eq!(
        ok("[string, int][]"),
        FieldType::List(Box::new(FieldType::Tuple(vec![
            FieldType::String,
            FieldType::Int32
        ])))
    );
}

#[test]
fn list_of_tuples_depth_2() {
    assert_eq!(
        ok("[string, int][][]"),
        FieldType::List(Box::new(FieldType::List(Box::new(FieldType::Tuple(vec![
            FieldType::String,
            FieldType::Int32
        ])))))
    );
}

#[test]
fn tuple_containing_list() {
    assert_eq!(
        ok("[string, int[]]"),
        FieldType::Tuple(vec![
            FieldType::String,
            FieldType::List(Box::new(FieldType::Int32))
        ])
    );
}

#[test]
fn tuple_containing_tuple() {
    assert_eq!(
        ok("[[string, int], bool]"),
        FieldType::Tuple(vec![
            FieldType::Tuple(vec![FieldType::String, FieldType::Int32]),
            FieldType::Bool,
        ])
    );
}

#[test]
fn tuple_containing_list_and_tuple() {
    assert_eq!(
        ok("[string, int[], [bool, float]]"),
        FieldType::Tuple(vec![
            FieldType::String,
            FieldType::List(Box::new(FieldType::Int32)),
            FieldType::Tuple(vec![FieldType::Bool, FieldType::Float32]),
        ])
    );
}

// ── Malformed: unknown primitives ─────────────────────────────────────────────

#[test]
fn unknown_primitive() {
    err("i64");
    err("usize");
    err("number");
}

#[test]
fn empty_string_is_error() {
    err("");
    err("   ");
}

// ── Malformed: bracket issues ─────────────────────────────────────────────────

#[test]
fn unclosed_bracket() {
    err("[string, int");
}

#[test]
fn unmatched_close_bracket() {
    // depth goes negative
    err("int]");
    err("string]");
    err("[string], int]");
}

#[test]
fn empty_list_element_type() {
    // `[]` — caught by list check, inner is empty
    err("[]");
}

#[test]
fn empty_tuple() {
    // `[  ]` — not caught by list check, inner is blank
    err("[  ]");
}

#[test]
fn trailing_comma_in_tuple() {
    // last element is ""
    err("[string, int,]");
}

#[test]
fn leading_comma_in_tuple() {
    err("[,string]");
}

// ── string(N..M) bounded lengths ─────────────────────────────────────────────

#[test]
fn string_exact() {
    assert_eq!(ok("string(3)"), FieldType::StringBounded(Some(3), Some(3)));
}

#[test]
fn string_max_only() {
    assert_eq!(ok("string(..10)"), FieldType::StringBounded(None, Some(10)));
}

#[test]
fn string_min_only() {
    assert_eq!(ok("string(2..)"), FieldType::StringBounded(Some(2), None));
}

#[test]
fn string_range() {
    assert_eq!(
        ok("string(2..8)"),
        FieldType::StringBounded(Some(2), Some(8))
    );
}

#[test]
fn string_bounded_zero_max() {
    assert_eq!(ok("string(..0)"), FieldType::StringBounded(None, Some(0)));
}

#[test]
fn string_bounded_invalid_min_gt_max() {
    err("string(10..5)");
}

#[test]
fn string_bounded_garbage() {
    err("string(abc)");
    err("string(1..z)");
    err("string(x..5)");
}

// ── Numeric ranges ────────────────────────────────────────────────────────────

#[test]
fn numeric_range_parse_int() {
    assert_eq!(
        ok("int(0..100)"),
        FieldType::Ranged(
            Box::new(FieldType::Int32),
            Some("0".into()),
            Some("100".into())
        )
    );
}

#[test]
fn numeric_range_parse_uint8() {
    assert_eq!(
        ok("uint8(0..255)"),
        FieldType::Ranged(
            Box::new(FieldType::UInt8),
            Some("0".into()),
            Some("255".into())
        )
    );
}

#[test]
fn numeric_range_parse_min_only() {
    assert_eq!(
        ok("int(18..)"),
        FieldType::Ranged(Box::new(FieldType::Int32), Some("18".into()), None)
    );
}

#[test]
fn numeric_range_parse_max_only() {
    assert_eq!(
        ok("int(..100)"),
        FieldType::Ranged(Box::new(FieldType::Int32), None, Some("100".into()))
    );
}

#[test]
fn numeric_range_parse_float() {
    assert_eq!(
        ok("float(0.0..1.0)"),
        FieldType::Ranged(
            Box::new(FieldType::Float32),
            Some("0.0".into()),
            Some("1.0".into())
        )
    );
}

#[test]
fn numeric_range_parse_negative() {
    assert_eq!(
        ok("int(-100..100)"),
        FieldType::Ranged(
            Box::new(FieldType::Int32),
            Some("-100".into()),
            Some("100".into())
        )
    );
}

#[test]
fn numeric_range_invalid_bound() {
    err("uint8(abc..100)");
    err("int(0..xyz)");
    err("uint8(0..300)"); // 300 overflows u8
}

#[test]
fn numeric_range_missing_dotdot() {
    err("int(0-100)");
    err("uint8(50)");
}

// ── Integration structs for range tests ──────────────────────────────────────

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct IntRow {
    n: i32,
}

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct NameAndInt {
    name: String,
    n: i32,
}

#[test]
fn numeric_range_value_in_range() {
    let src = "n:int(0..100)\n42\n";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap();
    assert_eq!(rows[0].n, 42);
}

#[test]
fn numeric_range_value_below_min() {
    let src = "n:int(18..)\n10\n";
    let result: Result<(Vec<IntRow>, _), Error> = from_str(src);
    assert!(result.is_err());
}

#[test]
fn numeric_range_value_above_max() {
    let src = "n:int(0..100)\n150\n";
    let result: Result<(Vec<IntRow>, _), Error> = from_str(src);
    assert!(result.is_err());
}

#[test]
fn numeric_range_boundary_values_inclusive() {
    let src = "n:int(0..10)\n0\n10\n";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap();
    assert_eq!(rows[0].n, 0);
    assert_eq!(rows[1].n, 10);
}

#[test]
fn numeric_range_empty_field_zero_out_of_range() {
    // Row has no value for `n`; zero default (0) is below min 18 → error.
    // Use two columns so the data row is non-empty (not skipped as blank line).
    let src = "name:string | n:int(18..)\nalice\n";
    let result: Result<(Vec<NameAndInt>, _), Error> = from_str(src);
    assert!(result.is_err());
}

#[test]
fn numeric_range_empty_field_zero_in_range() {
    // Row has no value for `n`; zero default (0) is within range 0..100 → ok.
    let src = "name:string | n:int(0..100)\nalice\n";
    let (rows, _): (Vec<NameAndInt>, _) = from_str(src).unwrap();
    assert_eq!(rows[0].n, 0);
}

#[test]
fn numeric_range_negative_bounds() {
    let src = "n:int(-100..100)\n-50\n0\n50\n";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap();
    assert_eq!(rows[0].n, -50);
    assert_eq!(rows[1].n, 0);
    assert_eq!(rows[2].n, 50);
}

// ── string[A,B,C] enum ────────────────────────────────────────────────────────

#[test]
fn string_enum_parse_three_variants() {
    assert_eq!(
        ok("string[Red, Green, Blue]"),
        FieldType::StringEnum(vec!["Red".into(), "Green".into(), "Blue".into()])
    );
}

#[test]
fn string_enum_parse_single_variant() {
    assert_eq!(
        ok("string[only]"),
        FieldType::StringEnum(vec!["only".into()])
    );
}

#[test]
fn string_enum_parse_no_spaces() {
    assert_eq!(
        ok("string[a,b,c]"),
        FieldType::StringEnum(vec!["a".into(), "b".into(), "c".into()])
    );
}

#[test]
fn string_enum_empty_variant_is_error() {
    err("string[a,,b]");
}

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct ColorRow {
    name: String,
    color: String,
}

#[test]
fn string_enum_valid_value() {
    let src = "name:string | color:string[Red, Green, Blue]\nalice | Red\nbob | Green\n";
    let (rows, _): (Vec<ColorRow>, _) = from_str(src).unwrap();
    assert_eq!(rows[0].color, "Red");
    assert_eq!(rows[1].color, "Green");
}

#[test]
fn string_enum_invalid_value_is_error() {
    let src = "name:string | color:string[Red, Green, Blue]\nalice | Purple\n";
    let result: Result<(Vec<ColorRow>, _), Error> = from_str(src);
    assert!(result.is_err());
}

#[test]
fn string_enum_as_list() {
    // string[A,B][] — a list of enum strings
    assert_eq!(
        ok("string[a,b][]"),
        FieldType::List(Box::new(FieldType::StringEnum(vec!["a".into(), "b".into()])))
    );
}

#[test]
fn string_enum_empty_field_not_in_enum_is_error() {
    // Empty field produces "" which is not in [Red, Green, Blue]
    let src = "name:string | color:string[Red, Green, Blue]\nalice\n";
    let result: Result<(Vec<ColorRow>, _), Error> = from_str(src);
    assert!(result.is_err());
}

#[test]
fn string_enum_whitespace_trimmed_in_variants() {
    // Variants should be trimmed — "Red" not " Red"
    assert_eq!(
        ok("string[ Red , Green ]"),
        FieldType::StringEnum(vec!["Red".into(), "Green".into()])
    );
}
