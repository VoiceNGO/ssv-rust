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
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 42);
}

#[test]
fn numeric_range_value_below_min() {
    let src = "n:int(18..)\n10\n";
    let result: Result<(Vec<IntRow>, _), Error> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn numeric_range_value_above_max() {
    let src = "n:int(0..100)\n150\n";
    let result: Result<(Vec<IntRow>, _), Error> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn numeric_range_boundary_values_inclusive() {
    let src = "n:int(0..10)\n0\n10\n";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 0);
    assert_eq!(rows[1].n, 10);
}

#[test]
fn numeric_range_empty_field_zero_out_of_range() {
    // Row has no value for `n`; zero default (0) is below min 18 → error.
    // Use two columns so the data row is non-empty (not skipped as blank line).
    let src = "name:string | n:int(18..)\nalice\n";
    let result: Result<(Vec<NameAndInt>, _), Error> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn numeric_range_empty_field_zero_in_range() {
    // Row has no value for `n`; zero default (0) is within range 0..100 → ok.
    let src = "name:string | n:int(0..100)\nalice\n";
    let (rows, _): (Vec<NameAndInt>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].n, 0);
}

#[test]
fn numeric_range_negative_bounds() {
    let src = "n:int(-100..100)\n-50\n0\n50\n";
    let (rows, _): (Vec<IntRow>, _) = from_str(src).unwrap().into_first();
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
    let (rows, _): (Vec<ColorRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].color, "Red");
    assert_eq!(rows[1].color, "Green");
}

#[test]
fn string_enum_invalid_value_is_error() {
    let src = "name:string | color:string[Red, Green, Blue]\nalice | Purple\n";
    let result: Result<(Vec<ColorRow>, _), Error> = from_str(src).map(|t| t.into_first());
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
    let result: Result<(Vec<ColorRow>, _), Error> = from_str(src).map(|t| t.into_first());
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

// ── Field aliases in tuples ───────────────────────────────────────────────────

#[test]
fn tuple_field_alias_simple() {
    // [name:string, age:int] → NamedTuple preserving field names
    assert_eq!(
        ok("[name:string, age:int]"),
        FieldType::NamedTuple(vec![
            ("name".into(), FieldType::String),
            ("age".into(), FieldType::Int32),
        ])
    );
}

#[test]
fn tuple_field_alias_nested() {
    // [father:[string, string], mother:[string, string]]
    let inner = FieldType::Tuple(vec![FieldType::String, FieldType::String]);
    assert_eq!(
        ok("[father:[string, string], mother:[string, string]]"),
        FieldType::NamedTuple(vec![
            ("father".into(), inner.clone()),
            ("mother".into(), inner),
        ])
    );
}

#[test]
fn tuple_field_alias_mixed_with_unnamed() {
    // Mix of named and unnamed → NamedTuple with "" for unnamed elements
    assert_eq!(
        ok("[x:int, string]"),
        FieldType::NamedTuple(vec![
            ("x".into(), FieldType::Int32),
            ("".into(), FieldType::String),
        ])
    );
}

#[test]
fn tuple_field_alias_with_list_element() {
    // [tags:string[], count:int]
    assert_eq!(
        ok("[tags:string[], count:int]"),
        FieldType::NamedTuple(vec![
            ("tags".into(), FieldType::List(Box::new(FieldType::String))),
            ("count".into(), FieldType::Int32),
        ])
    );
}

#[test]
fn tuple_field_alias_end_to_end() {
    // Full round-trip through the parser with aliased tuple fields.
    #[derive(Debug, PartialEq)]
    struct Row {
        parents: (String, String),
    }
    impl FromRow for Row {
        fn from_row(fields: &[(&str, ssv::types::Value)]) -> Result<Self, Error> {
            let mut parents = (String::new(), String::new());
            for (k, v) in fields {
                if *k == "parents" {
                    let elems = v.as_named_tuple()?;
                    parents = (
                        elems[0].1.as_string()?.to_string(),
                        elems[1].1.as_string()?.to_string(),
                    );
                }
            }
            Ok(Row { parents })
        }
    }
    let src = "parents:[father:string, mother:string]\nRob;Laura";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].parents, ("Rob".into(), "Laura".into()));
}

// ── Type aliases (#! TYPE) ────────────────────────────────────────────────────

#[test]
fn type_alias_simple_tuple() {
    // #! TYPE name = [string, string] — alias expands to a tuple.
    let src = "#! TYPE name = [string, string]\nname:name\nAlice;Bob";

    #[derive(Debug, PartialEq)]
    struct Row {
        name: (String, String),
    }
    impl FromRow for Row {
        fn from_row(fields: &[(&str, ssv::types::Value)]) -> Result<Self, Error> {
            let mut name = (String::new(), String::new());
            for (k, v) in fields {
                if *k == "name" {
                    let e = v.as_tuple()?;
                    name = (e[0].as_string()?.to_string(), e[1].as_string()?.to_string());
                }
            }
            Ok(Row { name })
        }
    }
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, ("Alice".into(), "Bob".into()));
}

#[test]
fn type_alias_chained() {
    // Second alias references the first.
    // quad = [pair, pair], pair = [string, string]
    // Outer tuple splits on ; (depth 1), inner on : (depth 2).
    let src = "#! DELIMITERS | ; :\n#! TYPE pair = [string, string]\n#! TYPE quad = [pair, pair]\nq:quad\na:b;c:d";

    #[derive(Debug, PartialEq)]
    struct Row {
        q: Vec<ssv::types::Value>,
    }
    impl FromRow for Row {
        fn from_row(fields: &[(&str, ssv::types::Value)]) -> Result<Self, Error> {
            let mut q = vec![];
            for (k, v) in fields {
                if *k == "q" {
                    q = v.as_tuple()?.to_vec();
                }
            }
            Ok(Row { q })
        }
    }
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    // quad is ([string,string], [string,string])
    assert_eq!(rows[0].q.len(), 2);
    assert_eq!(rows[0].q[0].as_tuple().unwrap().len(), 2);
}

#[test]
fn type_alias_used_as_list_element() {
    // alias[] — list of the aliased type.
    // List splits on ; (depth 1), each pair-tuple splits on : (depth 2).
    #[derive(Debug, PartialEq)]
    struct Row {
        names: Vec<ssv::types::Value>,
    }
    impl FromRow for Row {
        fn from_row(fields: &[(&str, ssv::types::Value)]) -> Result<Self, Error> {
            let mut names = vec![];
            for (k, v) in fields {
                if *k == "names" {
                    names = v.as_list()?.to_vec();
                }
            }
            Ok(Row { names })
        }
    }
    let src = "#! DELIMITERS | ; :\n#! TYPE pair = [string, string]\nnames:pair[]\na:b;c:d";
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].names.len(), 2);
}

#[test]
fn type_alias_duplicate_is_error() {
    let src = "#! TYPE name = string\n#! TYPE name = int\nn:name\nfoo";
    #[derive(Debug)]
    struct Dummy;
    impl FromRow for Dummy {
        fn from_row(_: &[(&str, ssv::types::Value)]) -> Result<Self, Error> {
            Ok(Dummy)
        }
    }
    let result: Result<(Vec<Dummy>, _), Error> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn type_alias_unknown_base_is_error() {
    let src = "#! TYPE bad = nonexistent\nn:bad\nfoo";
    #[derive(Debug)]
    struct Dummy;
    impl FromRow for Dummy {
        fn from_row(_: &[(&str, ssv::types::Value)]) -> Result<Self, Error> {
            Ok(Dummy)
        }
    }
    let result: Result<(Vec<Dummy>, _), Error> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn type_alias_with_field_alias_in_tuple() {
    // Alias that uses field-aliased tuple notation.
    let src = "#! TYPE person = [first:string, last:string]\np:person\nJohn;Doe";

    #[derive(Debug, PartialEq)]
    struct Row {
        p: (String, String),
    }
    impl FromRow for Row {
        fn from_row(fields: &[(&str, ssv::types::Value)]) -> Result<Self, Error> {
            let mut p = (String::new(), String::new());
            for (k, v) in fields {
                if *k == "p" {
                    let e = v.as_named_tuple()?;
                    p = (e[0].1.as_string()?.to_string(), e[1].1.as_string()?.to_string());
                }
            }
            Ok(Row { p })
        }
    }
    let (rows, _): (Vec<Row>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].p, ("John".into(), "Doe".into()));
}

// ── Regex types ───────────────────────────────────────────────────────────────

#[test]
fn regex_type_parse_simple() {
    assert_eq!(ok("/[a-z]+/"), FieldType::Regex("[a-z]+".into()));
}

#[test]
fn regex_type_parse_complex() {
    assert_eq!(
        ok(r"/^\d{4}-\d{2}-\d{2}$/"),
        FieldType::Regex(r"^\d{4}-\d{2}-\d{2}$".into())
    );
}

#[test]
fn regex_type_empty_pattern() {
    // // is a valid regex (matches everything)
    assert_eq!(ok("//"), FieldType::Regex("".into()));
}

#[test]
fn regex_type_invalid_pattern_is_error() {
    err("/[unclosed/");
    err("/(unmatched/");
}

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct EmailRow {
    email: String,
}

#[test]
fn regex_type_alias_valid_value() {
    let src = "#! TYPE email = /.+@.+\\..+/\nemail:email\nbob@example.com\n";
    let (rows, _): (Vec<EmailRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].email, "bob@example.com");
}

#[test]
fn regex_type_alias_invalid_value() {
    let src = "#! TYPE email = /.+@.+\\..+/\nemail:email\nnot-an-email\n";
    let result: Result<(Vec<EmailRow>, _), Error> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn regex_type_inline_in_header() {
    // Regex used directly in the header without a TYPE alias
    let src = "email:/.+@.+\\..+/\nbob@example.com\n";
    let (rows, _): (Vec<EmailRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].email, "bob@example.com");
}

#[test]
fn regex_type_roundtrip() {
    use ssv::{to_string, Tables};
    let src = "#! TYPE email = /.+@.+\\..+/\nemail:email\nbob@example.com\n";
    let tables: Tables<EmailRow> = from_str(src).unwrap();
    let out = to_string(&tables).unwrap();
    // The TYPE directive must be preserved in the output
    assert!(out.contains("#! TYPE email = /.+@.+\\..+/"), "got: {}", out);
    // The data must survive the round-trip
    let tables2: Tables<EmailRow> = from_str(&out).unwrap();
    let (rows, _) = tables2.into_first();
    assert_eq!(rows[0].email, "bob@example.com");
}

#[test]
fn regex_type_unicode() {
    // Unicode character classes work (RE2 unicode enabled by default)
    // \p{L} is a unicode letter class
    let src = "#! TYPE word = /\\p{L}+/\nword:word\nhello\nworld\n";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct WordRow { word: String }
    let (rows, _): (Vec<WordRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].word, "hello");
    assert_eq!(rows[1].word, "world");
}

// ── Regex compat check ────────────────────────────────────────────────────────

#[test]
fn regex_compat_rejects_string_start_anchor() {
    err(r"/\Afoo/");
}

#[test]
fn regex_compat_rejects_string_end_anchor_z() {
    err(r"/foo\z/");
}

#[test]
fn regex_compat_rejects_string_end_anchor_Z() {
    err(r"/foo\Z/");
}

#[test]
fn regex_compat_rejects_rust_named_group() {
    err("/(?P<name>foo)/");
}

#[test]
fn regex_compat_rejects_rust_named_backref() {
    err("/(?P=name)/");
}

#[test]
fn regex_compat_rejects_inline_comment() {
    err("/(?#a comment)foo/");
}

#[test]
fn regex_compat_rejects_standalone_inline_flag() {
    err("/(?i)foo/");
}

#[test]
fn regex_compat_rejects_verbose_flag_in_group() {
    err("/(?x:foo bar)/");
}

#[test]
fn regex_compat_rejects_posix_class() {
    err("/[[:alpha:]]+/");
}

#[test]
fn regex_compat_rejects_symmetric_difference() {
    err("/[a~~b]/");
}

#[test]
fn regex_compat_allows_inline_flag_group_i_m_s() {
    // (?i:...) / (?m:...) / (?s:...) are fine (supported in modern parsers)
    assert!(parse_type("/(?i:foo)/").is_ok());
    assert!(parse_type("/(?m:^foo)/").is_ok());
    assert!(parse_type("/(?s:.+)/").is_ok());
}

#[test]
fn disable_regex_check_allows_rust_only_patterns() {
    use ssv::from_str;
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct ValRow { val: String }
    // \A is blocked by default
    let src_bad = "#! TYPE t = /\\Afoo/\nval:t\nfoo\n";
    assert!(from_str::<ValRow>(src_bad).is_err());
    // DISABLE_REGEX_CHECK bypasses the check
    let src_ok = "#! DISABLE_REGEX_CHECK\n#! TYPE t = /\\Afoo/\nval:t\nfoo\n";
    assert!(from_str::<ValRow>(src_ok).is_ok());
}

#[test]
fn disable_regex_check_round_trips() {
    use ssv::{from_str, to_string, Tables};
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct ValRow { val: String }
    let src = "#! DISABLE_REGEX_CHECK\n#! TYPE t = /\\Afoo/\nval:t\nfoo\n";
    let tables: Tables<ValRow> = from_str(src).unwrap();
    let out = to_string(&tables).unwrap();
    assert!(out.contains("#! DISABLE_REGEX_CHECK"), "got: {}", out);
}
