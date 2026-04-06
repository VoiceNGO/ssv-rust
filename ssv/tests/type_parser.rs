/// Edge-case tests for the type-expression parser.
use ssv::types::{FieldType, parse_type};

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
