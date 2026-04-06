use ssv::{from_str, to_string, Config, Error, FromRow, SsvType, ToRow};

// ── Test structs ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct Person {
    name: String,
    age: i32,
    score: f32,
    active: bool,
}

// Default delimiters: ['|', ';']
// '|' separates columns, ';' separates list/tuple elements within a column.
#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithLists {
    label: String,
    counts: Vec<i32>,
    flags: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithTuple {
    label: String,
    coord: (i32, i32),
}

// ── Round-trip helpers ────────────────────────────────────────────────────────

fn round_trip<T>(rows: Vec<T>) -> Vec<T>
where
    T: ssv::FromRow + ssv::ToRow + std::fmt::Debug + PartialEq,
{
    let tables = ssv::Tables::single(rows, Config::default());
    let s = to_string(&tables).expect("serialize failed");
    from_str::<T>(&s).expect("parse failed").into_first().0
}

// ── Basic parse ───────────────────────────────────────────────────────────────

#[test]
fn parse_basic() {
    let src = "
# this is a comment
name:string | age:int | score:float | active:bool
Alice        | 30      | 9.5         | true
Bob          | 25      | 7.0         | false
";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        Person {
            name: "Alice".into(),
            age: 30i32,
            score: 9.5f32,
            active: true
        }
    );
    assert_eq!(
        rows[0],
        Person {
            name: "Alice".into(),
            age: 30i32,
            score: 9.5f32,
            active: true
        }
    );
}

// ── Comments and blank lines are skipped ─────────────────────────────────────

#[test]
fn comments_and_blanks() {
    let src = "
# header comment

name:string | age:int | score:float | active:bool

# mid-document comment
Charlie | 40 | 5.5 | true

";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Charlie");
}

// ── Escape sequences ──────────────────────────────────────────────────────────

#[test]
fn escape_column_delimiter_in_value() {
    let src = r"name:string | age:int | score:float | active:bool
pipe\|name | 1 | 1.0 | false";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "pipe|name");
}

#[test]
fn escape_list_delimiter_in_string_value() {
    // ';' is delimiters[1]; it must be escaped to appear in a plain string field
    let src = "name:string | age:int | score:float | active:bool\nhello\\;world | 1 | 1.0 | false";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "hello;world");
}

#[test]
fn unescaped_list_delimiter_in_string_throws() {
    // ';' unescaped in a plain string field is ambiguous — throw
    let src = "name:string | age:int | score:float | active:bool\nhello;world | 1 | 1.0 | false";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(
        err,
        Error::UnescapedDelimiter { delimiter: ';', .. }
    ));
}

#[test]
fn escape_backslash() {
    let src = r"name:string | age:int | score:float | active:bool
back\\slash | 1 | 1.0 | false";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "back\\slash");
}

#[test]
fn escape_newline() {
    let src = "name:string | age:int | score:float | active:bool\nline\\none | 1 | 1.0 | false";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "line\none");
}

#[test]
fn unknown_escape_throws() {
    let src = "name:string | age:int | score:float | active:bool\n\\xbad | 1 | 1.0 | false";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::UnknownEscapeSequence('x')));
}

// ── Type conversion errors ────────────────────────────────────────────────────

#[test]
fn bad_int_throws() {
    let src =
        "name:string | age:int | score:float | active:bool\nAlice | notanint | 1.0f32 | false";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::ConversionError { ref field, .. } if field == "age"));
}

#[test]
fn bad_float_throws() {
    let src = "name:string | age:int | score:float | active:bool\nAlice | 1 | notafloat | false";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::ConversionError { ref field, .. } if field == "score"));
}

#[test]
fn bad_bool_throws() {
    let src = "name:string | age:int | score:float | active:bool\nAlice | 1 | 1.0 | yes";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::ConversionError { ref field, .. } if field == "active"));
}

// ── Empty / missing fields become zero values ─────────────────────────────────

#[test]
fn empty_fields_are_zero() {
    let src = "name:string | age:int | score:float | active:bool\n | | | ";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].age, 0i32);
    assert_eq!(rows[0].score, 0.0f32);
}

#[test]
fn missing_trailing_fields_are_zero() {
    let src = "name:string | age:int | score:float | active:bool\nOnlyName";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].age, 0i32);
    assert_eq!(rows[0].score, 0.0f32);
}

// ── Too many fields ───────────────────────────────────────────────────────────

#[test]
fn too_many_fields_throws() {
    let src = "name:string | age:int | score:float | active:bool\nAlice | 1 | 1.0 | true | extra";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::TooManyFields { .. }));
}

// ── Lists: delimiters[1] (';') separates elements ────────────────────────────

#[test]
fn parse_lists() {
    // ';' is delimiters[1], separates list elements within a column
    let src = "label:string | counts:int[] | flags:bool[]\nfoo | 1;2;3 | true;false;true";
    let (rows, _): (Vec<WithLists>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].counts, vec![1i32, 2i32, 3i32]);
    assert_eq!(rows[0].flags, vec![true, false, true]);
}

#[test]
fn empty_list_field_is_empty_vec() {
    let src = "label:string | counts:int[] | flags:bool[]\nfoo | | ";
    let (rows, _): (Vec<WithLists>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].counts, Vec::<i32>::new());
}

#[test]
fn missing_list_field_is_empty_vec() {
    let src = "label:string | counts:int[] | flags:bool[]\nfoo";
    let (rows, _): (Vec<WithLists>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].counts, Vec::<i32>::new());
    assert_eq!(rows[0].flags, Vec::<bool>::new());
}

// ── Tuples: delimiters[1] (';') separates tuple fields ───────────────────────

#[test]
fn parse_tuple() {
    let src = "label:string | coord:[int, int]\norigin | 0;0";
    let (rows, _): (Vec<WithTuple>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].coord, (0i32, 0i32));
}

#[test]
fn wrong_tuple_arity_throws() {
    let src = "label:string | coord:[int, int]\norigin | 0;0;1";
    let err = from_str::<WithTuple>(src).unwrap_err();
    assert!(matches!(err, Error::ConversionError { .. }));
}

// ── Custom delimiters via #! DELIMITERS directive ─────────────────────────────

#[test]
fn custom_delimiter() {
    let src = "#! DELIMITERS ^\nname:string ^ age:int ^ score:float ^ active:bool\nDave ^ 50 ^ 3.14 ^ true";
    let (rows, config): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Dave");
    assert_eq!(rows[0].age, 50);
    assert_eq!(config.delimiters, vec!['^']);
}

// ── Delimiter validation via #! DELIMITERS ────────────────────────────────────

#[test]
fn illegal_delimiter_letter() {
    let src = "#! DELIMITERS a\nx:string\nfoo";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::IllegalDelimiter('a')));
}

#[test]
fn illegal_primary_delimiter_colon() {
    let src = "#! DELIMITERS :\nx:string\nfoo";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::IllegalPrimaryDelimiter(':')));
}

#[test]
fn empty_delimiter_list_in_comment() {
    // A DELIMITERS line with no chars is a parse error
    let src = "#! DELIMITERS\nx:string\nfoo";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::InvalidHeader(_)));
}

#[test]
fn duplicate_delimiter_in_comment() {
    let src = "#! DELIMITERS | |\nx:string\nfoo";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::InvalidHeader(_)));
}

#[test]
fn bare_hash_delimiters_is_ignored() {
    // bare `# DELIMITERS` must be treated as a comment, not a directive
    let src = "# DELIMITERS ^\nname:string | age:int | score:float | active:bool\nDave | 50 | 3.14 | true";
    let (rows, config): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Dave");
    // default delimiters in effect (bare # was not a directive)
    assert_eq!(config.delimiters, vec!['|', ';']);
}

// ── Not enough delimiters ─────────────────────────────────────────────────────

#[test]
fn not_enough_delimiters_for_list() {
    // Only one delimiter provided; lists need at least two
    let src = "#! DELIMITERS |\nlabel:string | counts:int[]\nfoo | 1;2;3";
    let err = from_str::<WithLists>(src).unwrap_err();
    assert!(matches!(err, Error::NotEnoughDelimiters { .. }));
}

// ── Serialize / round-trip ────────────────────────────────────────────────────

#[test]
fn round_trip_basic() {
    let original = vec![
        Person {
            name: "Alice".into(),
            age: 30i32,
            score: 9.5f32,
            active: true,
        },
        Person {
            name: "Bob".into(),
            age: 25i32,
            score: 7.125f32,
            active: false,
        },
    ];
    assert_eq!(round_trip(original.clone()), original);
}

#[test]
fn round_trip_lists() {
    let original = vec![
        WithLists {
            label: "x".into(),
            counts: vec![1i32, 2i32, 3i32],
            flags: vec![true, false],
        },
        WithLists {
            label: "y".into(),
            counts: vec![],
            flags: vec![],
        },
    ];
    assert_eq!(round_trip(original.clone()), original);
}

#[test]
fn round_trip_tuple() {
    let original = vec![
        WithTuple {
            label: "p".into(),
            coord: (3i32, 4i32),
        },
        WithTuple {
            label: "q".into(),
            coord: (0i32, 0i32),
        },
    ];
    assert_eq!(round_trip(original.clone()), original);
}

#[test]
fn round_trip_escape_in_string() {
    let original = vec![
        Person {
            name: "pipe|here".into(),
            age: 1i32,
            score: 1.0f32,
            active: false,
        },
        Person {
            name: "semi;here".into(),
            age: 2i32,
            score: 2.0f32,
            active: true,
        },
        Person {
            name: "back\\slash".into(),
            age: 3i32,
            score: 3.0f32,
            active: false,
        },
        Person {
            name: "new\nline".into(),
            age: 4i32,
            score: 4.0f32,
            active: true,
        },
    ];
    assert_eq!(round_trip(original.clone()), original);
}

#[test]
fn serialize_produces_correct_header() {
    let tables = ssv::Tables::single(vec![] as Vec<Person>, Config::default());
    let s = to_string(&tables).unwrap();
    let mut lines = s.lines();
    assert_eq!(lines.next().unwrap(), "#! DELIMITERS | ;");
    assert_eq!(
        lines.next().unwrap(),
        "name:string | age:int | score:float | active:bool"
    );
}

#[test]
fn serialize_list_uses_second_delimiter() {
    let tables = ssv::Tables::single(
        vec![WithLists {
            label: "x".into(),
            counts: vec![1i32, 2i32, 3i32],
            flags: vec![true],
        }],
        Config::default(),
    );
    let s = to_string(&tables).unwrap();
    let data_line = s.lines().nth(2).unwrap(); // line 0: DELIMITERS, line 1: header, line 2: data
    assert_eq!(data_line, "x | 1;2;3 | true");
}

#[test]
fn serialize_tuple_uses_second_delimiter() {
    let tables = ssv::Tables::single(
        vec![WithTuple {
            label: "p".into(),
            coord: (3i32, 4i32),
        }],
        Config::default(),
    );
    let s = to_string(&tables).unwrap();
    let data_line = s.lines().nth(2).unwrap();
    assert_eq!(data_line, "p | 3;4");
}

// ── Tuple arities 3–8 via derive macros ──────────────────────────────────────

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithTuple3 { label: String, t: (i32, i32, i32) }

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithTuple4 { label: String, t: (i32, i32, i32, i32) }

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithTuple5 { label: String, t: (i32, i32, i32, i32, i32) }

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithTuple6 { label: String, t: (i32, i32, i32, i32, i32, i32) }

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithTuple7 { label: String, t: (i32, i32, i32, i32, i32, i32, i32) }

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct WithTuple8 { label: String, t: (i32, i32, i32, i32, i32, i32, i32, i32) }

#[test]
fn tuple_arity_3_round_trip() {
    let src = "#! DELIMITERS | ; :\nlabel:string | t:[int,int,int]\nfoo | 1;2;3";
    let (rows, _): (Vec<WithTuple3>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].t, (1, 2, 3));
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn tuple_arity_4_round_trip() {
    let src = "#! DELIMITERS | ; :\nlabel:string | t:[int,int,int,int]\nfoo | 1;2;3;4";
    let (rows, _): (Vec<WithTuple4>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].t, (1, 2, 3, 4));
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn tuple_arity_5_round_trip() {
    let src = "#! DELIMITERS | ; :\nlabel:string | t:[int,int,int,int,int]\nfoo | 1;2;3;4;5";
    let (rows, _): (Vec<WithTuple5>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].t, (1, 2, 3, 4, 5));
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn tuple_arity_6_round_trip() {
    let src = "#! DELIMITERS | ; :\nlabel:string | t:[int,int,int,int,int,int]\nfoo | 1;2;3;4;5;6";
    let (rows, _): (Vec<WithTuple6>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].t, (1, 2, 3, 4, 5, 6));
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn tuple_arity_7_round_trip() {
    let src = "#! DELIMITERS | ; :\nlabel:string | t:[int,int,int,int,int,int,int]\nfoo | 1;2;3;4;5;6;7";
    let (rows, _): (Vec<WithTuple7>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].t, (1, 2, 3, 4, 5, 6, 7));
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn tuple_arity_8_round_trip() {
    let src = "#! DELIMITERS | ; :\nlabel:string | t:[int,int,int,int,int,int,int,int]\nfoo | 1;2;3;4;5;6;7;8";
    let (rows, _): (Vec<WithTuple8>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].t, (1, 2, 3, 4, 5, 6, 7, 8));
    assert_eq!(round_trip(rows.clone()), rows);
}

// ── Bool: 0 / 1 support ───────────────────────────────────────────────────────

#[test]
fn bool_accepts_zero_and_one() {
    let src = "
name:string | active:bool
Alice        | 1
Bob          | 0
";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].active, true);
    assert_eq!(rows[1].active, false);
}

#[test]
fn bool_rejects_other_values() {
    let src = "
name:string | active:bool
Alice        | 2
";
    let result: Result<(Vec<Person>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err());
}

#[test]
fn bool_in_list_accepts_zero_and_one() {
    let src = "
label:string | flags:bool[]
x            | 1;0;1
";
    let (rows, _): (Vec<WithLists>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].flags, vec![true, false, true]);
}

// ── Extended numeric SsvType impls ────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct ExtendedInts {
    a: i8,
    b: i16,
    c: i64,
    d: i128,
}

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct ExtendedUInts {
    a: usize,
    b: u8,
    c: u16,
    d: u64,
    e: u128,
}

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct ExtendedFloat {
    x: f64,
}

#[test]
fn extended_signed_ints_parse_and_round_trip() {
    let src = "
a:int8 | b:int16 | c:int64 | d:int128
-128   | -32768  | -1000000000000 | 42
127    | 32767   | 9999999999999  | -1
";
    let (rows, _): (Vec<ExtendedInts>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0], ExtendedInts { a: -128, b: -32768, c: -1_000_000_000_000, d: 42 });
    assert_eq!(rows[1], ExtendedInts { a: 127, b: 32767, c: 9_999_999_999_999, d: -1 });
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn extended_unsigned_ints_parse_and_round_trip() {
    let src = "
a:uint | b:uint8 | c:uint16 | d:uint64 | e:uint128
0      | 0       | 0        | 0        | 0
100    | 255     | 65535    | 18446744073709551615 | 1
";
    let (rows, _): (Vec<ExtendedUInts>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0], ExtendedUInts { a: 0, b: 0, c: 0, d: 0, e: 0 });
    assert_eq!(rows[1], ExtendedUInts { a: 100, b: 255, c: 65535, d: u64::MAX, e: 1 });
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn extended_float64_parse_and_round_trip() {
    let src = "
x:float64
3.141592653589793
-0.0
1.7976931348623157e308
";
    let (rows, _): (Vec<ExtendedFloat>, _) = from_str(src).unwrap().into_first();
    assert!((rows[0].x - std::f64::consts::PI).abs() < 1e-15);
    assert_eq!(rows[1].x, -0.0_f64);
    assert_eq!(round_trip(rows.clone()), rows);
}

#[test]
fn extended_int_empty_field_is_zero() {
    let src = "
a:int8 | b:int16 | c:int64 | d:int128
       |         |         |
";
    let (rows, _): (Vec<ExtendedInts>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0], ExtendedInts { a: 0, b: 0, c: 0, d: 0 });
}

#[test]
fn extended_uint_empty_field_is_zero() {
    let src = "
a:uint | b:uint8 | c:uint16 | d:uint64 | e:uint128
       |         |          |          |
";
    let (rows, _): (Vec<ExtendedUInts>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0], ExtendedUInts { a: 0, b: 0, c: 0, d: 0, e: 0 });
}

// ── Markdown table support ────────────────────────────────────────────────────

#[test]
fn markdown_separator_line_is_skipped() {
    // The `| --- | --- |` separator row must be silently ignored.
    let src = "
| name:string | age:int | score:float | active:bool |
| ----------- | ------- | ----------- | ----------- |
| Alice        | 30      | 9.5         | true        |
| Bob          | 25      | 7.0         | false       |
";
    let (rows, _): (Vec<Person>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "Alice");
    assert_eq!(rows[1].name, "Bob");
}

#[test]
fn markdown_separator_various_dash_widths() {
    // Separator lines with varying numbers of dashes are all skipped.
    let src = "
| name:string | age:int |
|---|---|
| Charlie | 40 |
";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NameAge {
        name: String,
        age: i32,
    }
    let (rows, _): (Vec<NameAge>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Charlie");
    assert_eq!(rows[0].age, 40);
}

#[test]
fn markdown_separator_no_surrounding_pipes() {
    // A separator that is just dashes (no pipes) is also ignored since
    // it consists only of whitespace and '-'.
    let src = "
name:string | age:int
----------- | -------
Diana       | 22
";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NameAge2 {
        name: String,
        age: i32,
    }
    let (rows, _): (Vec<NameAge2>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Diana");
}

// ── Empty column semantics ────────────────────────────────────────────────────
//
// Rules:
//   1. Empty header col + empty data col  → OK, silently skipped
//   2. Empty header col + non-empty data  → TooManyFields error (no shifting)
//   3. Non-empty header col + empty data  → zero value
//   4. Non-empty header col + missing data (row too short) → zero value
//   5. Extra data cols beyond header length that are empty → OK
//   6. Extra data cols beyond header length that are non-empty → TooManyFields

// Case 1 + 3: surrounding pipes on both header and data — empty anchor cols are
// ignored, real cols map correctly without shifting.
#[test]
fn empty_header_col_empty_data_col_is_ok() {
    // Leading and trailing `|` create empty cols in both header and data.
    // They must align and both be empty — no error, no shifting.
    let src = "| name:string | age:int |\n| Alice | 30 |";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NA { name: String, age: i32 }
    let (rows, _): (Vec<NA>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Alice");
    assert_eq!(rows[0].age, 30);
}

// Case 2: non-empty data in a leading empty header col → error.
// This is the README's "Not valid" example: `24 | bob` with `| name: string |`.
#[test]
fn data_in_leading_empty_header_col_is_error() {
    let src = "| name:string |\n24 | Alice |";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::TooManyFields { .. }));
}

// Case 2: non-empty data in a trailing empty header col → error.
#[test]
fn data_in_trailing_empty_header_col_is_error() {
    // Header has a trailing empty col; data fills it with a value.
    let src = "| name:string |\nAlice | intruder";
    let err = from_str::<Person>(src).unwrap_err();
    assert!(matches!(err, Error::TooManyFields { .. }));
}

// Case 2: empty col in the interior of the header; data provides a value there → error.
#[test]
fn data_in_interior_empty_header_col_is_error() {
    // Header: name | (empty) | age — the middle col has no field.
    // Data:   Alice | oops   | 30  — "oops" sits in the empty header col.
    let src = "name:string | | age:int\nAlice | oops | 30";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NA2 { name: String, age: i32 }
    let err = from_str::<NA2>(src).unwrap_err();
    assert!(matches!(err, Error::TooManyFields { .. }));
}

// Case 1 interior: empty interior header col with empty data col → OK.
#[test]
fn empty_interior_header_col_with_empty_data_col_is_ok() {
    let src = "name:string | | age:int\nAlice | | 30";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NA3 { name: String, age: i32 }
    let (rows, _): (Vec<NA3>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Alice");
    assert_eq!(rows[0].age, 30);
}

// Case 3: non-empty header col, empty data col → zero value (no error).
#[test]
fn empty_data_col_for_real_header_col_is_zero() {
    let src = "name:string | age:int\nAlice |";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NA4 { name: String, age: i32 }
    let (rows, _): (Vec<NA4>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Alice");
    assert_eq!(rows[0].age, 0);
}

// Case 4: data row is shorter than header → missing trailing cols are zero.
#[test]
fn data_row_shorter_than_header_trailing_cols_are_zero() {
    let src = "name:string | age:int | score:float\nAlice";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NAS { name: String, age: i32, score: f32 }
    let (rows, _): (Vec<NAS>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Alice");
    assert_eq!(rows[0].age, 0);
    assert_eq!(rows[0].score, 0.0);
}

// Case 5: extra data cols beyond header length, all empty → OK.
#[test]
fn extra_trailing_empty_data_cols_are_ok() {
    // Data row has more `|`-separated cells than the header, but extras are empty.
    let src = "name:string | age:int\nAlice | 30 | | |";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NA5 { name: String, age: i32 }
    let (rows, _): (Vec<NA5>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Alice");
    assert_eq!(rows[0].age, 30);
}

// Case 6: extra data col beyond header length is non-empty → error.
#[test]
fn extra_trailing_non_empty_data_col_is_error() {
    let src = "name:string | age:int\nAlice | 30 | extra";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NA6 { name: String, age: i32 }
    let err = from_str::<NA6>(src).unwrap_err();
    assert!(matches!(err, Error::TooManyFields { .. }));
}

// Columns never shift: even with a leading empty header col, the second real
// header col still maps to the second data col, not the first.
#[test]
fn columns_never_shift() {
    // Header col 0: empty, col 1: name, col 2: age
    // Data  col 0: empty, col 1: Alice, col 2: 30
    // If shifting were happening, name would incorrectly get "Alice" from col 0.
    let src = "| name:string | age:int\n | Alice | 30";
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct NA7 { name: String, age: i32 }
    let (rows, _): (Vec<NA7>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].name, "Alice");
    assert_eq!(rows[0].age, 30);
}

// ── #[ssv(range = "...")] derive attribute ────────────────────────────────────

#[test]
fn ssv_range_attr_in_header() {
    // The #[ssv(range)] attribute should propagate to the serialized header so
    // that range validation is applied when the output is re-parsed.
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct Score {
        name: String,
        #[ssv(range = "0..100")]
        score: i32,
    }

    let header = Score::ssv_header();
    let (_, ft) = header.iter().find(|(n, _)| *n == "score").unwrap();
    assert!(
        matches!(ft, ssv::FieldType::Ranged(_, Some(min), Some(max)) if min == "0" && max == "100"),
        "expected Ranged(Int32, Some(\"0\"), Some(\"100\")), got {ft:?}"
    );
}

#[test]
fn ssv_range_attr_round_trip_valid() {
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct Score {
        name: String,
        #[ssv(range = "0..100")]
        score: i32,
    }

    let rows = vec![
        Score { name: "Alice".into(), score: 95 },
        Score { name: "Bob".into(),   score: 0  },
    ];
    let serialized = to_string(&ssv::Tables::single(rows.clone(), Config::default())).unwrap();
    assert!(serialized.contains("(0..100)"), "serialized header missing range: {serialized}");
    let (parsed, _): (Vec<Score>, _) = from_str::<Score>(&serialized).unwrap().into_first();
    assert_eq!(parsed, rows);
}

#[test]
fn ssv_range_attr_round_trip_rejects_out_of_range() {
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct Score {
        name: String,
        #[ssv(range = "0..100")]
        score: i32,
    }

    let src = "name:string | score:int(0..100)\nAlice | 200";
    let result: Result<(Vec<Score>, _), _> = from_str(src).map(|t| t.into_first());
    assert!(result.is_err(), "expected error for out-of-range value");
}

#[test]
fn ssv_range_attr_open_ended() {
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct MinOnly {
        #[ssv(range = "18..")]
        age: i32,
    }

    let (_, ft) = MinOnly::ssv_header().into_iter().next().unwrap();
    assert!(
        matches!(ft, ssv::FieldType::Ranged(_, Some(_), None)),
        "expected Ranged with min only, got {ft:?}"
    );

    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct MaxOnly {
        #[ssv(range = "..255")]
        level: i32,
    }

    let (_, ft) = MaxOnly::ssv_header().into_iter().next().unwrap();
    assert!(
        matches!(ft, ssv::FieldType::Ranged(_, None, Some(_))),
        "expected Ranged with max only, got {ft:?}"
    );
}

// ── Named tuple / SsvType derive ─────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, ssv::SsvType)]
struct Name {
    first: String,
    last: String,
}

#[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
struct Family {
    father: Name,
    mother: Name,
}

#[test]
fn named_tuple_parse() {
    let src = "father:[first:string, last:string] | mother:[first:string, last:string]\nRob;Petrie | Laura;Petrie\n";
    let (rows, _): (Vec<Family>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].father.first, "Rob");
    assert_eq!(rows[0].father.last, "Petrie");
    assert_eq!(rows[0].mother.first, "Laura");
    assert_eq!(rows[0].mother.last, "Petrie");
}

#[test]
fn named_tuple_round_trip() {
    let src = "father:[first:string, last:string] | mother:[first:string, last:string]\nRob;Petrie | Laura;Petrie\n";
    let tables = from_str::<Family>(src).unwrap();
    let (rows, config) = tables.into_first();
    let out = to_string(&ssv::Tables::single(rows.clone(), config)).unwrap();
    let (rows2, _): (Vec<Family>, _) = from_str::<Family>(&out).unwrap().into_first();
    assert_eq!(rows, rows2);
}

#[test]
fn named_tuple_positional_fallback() {
    // Anonymous tuple (String, String) should work with a named SSV field
    #[derive(Debug, Clone, PartialEq, FromRow, ToRow)]
    struct AnonRow {
        father: (String, String),
    }
    let src = "father:[first:string, last:string]\nRob;Petrie\n";
    let (rows, _): (Vec<AnonRow>, _) = from_str(src).unwrap().into_first();
    assert_eq!(rows[0].father, ("Rob".into(), "Petrie".into()));
}

#[test]
fn named_tuple_ssv_type_header() {
    assert!(matches!(
        <Name as SsvType>::ssv_type(),
        ssv::FieldType::NamedTuple(_)
    ));
}
