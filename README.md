# ssv — Rust SSV parser/serializer

Rust implementation of the [SSV format](../ssv). Fully spec-compliant: multi-table documents, all numeric types, nullable fields, type aliases, regex custom types, and comment/blank-line round-trip preservation.

## Setup

```toml
[dependencies]
ssv = { path = "..." }
```

The crate is a workspace of two packages: `ssv` (the library) and `ssv_derive` (the proc-macros). You only depend on `ssv`; the derive macros are re-exported from it.

## Quick start

```rust
use ssv::{from_str, to_string, FromRow, ToRow};

#[derive(Debug, FromRow, ToRow)]
struct Record {
    name:   String,
    age:    i32,
    score:  f32,
    active: bool,
    tags:   Vec<String>,
}

let src = r#"
name:string | age:int | score:float | active:bool | tags:string[]
Alice        | 30      | 9.5         | true         | rust;pl
Bob          | 25      | 7.0         | false        |
"#;

let tables = ssv::from_str::<Record>(src)?;
let (rows, config) = tables.into_first();
```

## API

```rust
// Parse
fn from_str<T: FromRow>(src: &str)              -> Result<Tables<T>, Error>
fn from_file<T: FromRow>(path: impl AsRef<Path>) -> Result<Tables<T>, Error>

// Serialize
fn to_string<T: ToRow>(tables: &Tables<T>)                        -> Result<String, Error>
fn to_file<T: ToRow>(path: impl AsRef<Path>, tables: &Tables<T>)  -> Result<(), Error>
```

`to_string(from_str(src)?)` is a valid round-trip: parser comments, comments, and blank lines are all preserved.

## Derive macros

| Macro     | Purpose                                                     |
| --------- | ----------------------------------------------------------- |
| `FromRow` | Deserialize a struct from an SSV row                        |
| `ToRow`   | Serialize a struct to an SSV row; generates the header      |
| `SsvType` | Use a struct as a named-tuple field inside another SSV type |

`FromRow` ignores unknown fields in the header (extra columns are silently skipped). Missing fields get the zero value for their type. `ToRow` and `FromRow` should almost always be derived together.

### Numeric range constraints

Use the `#[ssv(range = "min..max")]` field attribute to attach a range constraint to a numeric field in the generated header:

```rust
#[derive(ToRow, FromRow)]
struct Player {
    name:  String,
    #[ssv(range = "0..100")]
    score: u8,
    #[ssv(range = "18..")]
    age:   u8,
}
// Generates header: name:string | score:uint8(0..100) | age:uint8(18..)
```

### Named-tuple fields with `SsvType`

A struct that derives `SsvType` can be used as a field type inside `ToRow`/`FromRow` structs. It maps to an SSV named tuple and supports both named and positional access in the parsed value:

```rust
#[derive(SsvType)]
struct Point { x: f32, y: f32 }

#[derive(FromRow, ToRow)]
struct Path { label: String, origin: Point }
```

## Multiple tables

`from_str` always returns `Tables<T>`, which holds all tables in the document.

```rust
let tables = ssv::from_str::<Row>(src)?;

// Index access
let first  = &tables[0];

// Named access (requires #! TABLE name in the source)
let colors = &tables["colors"];

// Single-table shorthand
let (rows, config) = tables.into_first();
```

`Table<T>` fields:

```rust
pub struct Table<T> {
    pub name:             Option<String>,
    pub rows:             Vec<T>,
    pub config:           Config,
    pub pre_comments:     Vec<String>,      // comments before the header
    pub inline_comments:  BTreeMap<usize, Vec<String>>,  // before rows[i]
    pub trailing_comments: Vec<String>,
}
```

Construct a single-table `Tables` for serialization with `Tables::single(rows, config)`.

## Config

All parser-comment settings from the SSV spec are reflected in `Config`:

```rust
pub struct Config {
    pub delimiters:                 Vec<char>,   // default: ['|', ';']
    pub disable_binary_numbers:     bool,
    pub disable_octal_numbers:      bool,
    pub disable_hex_numbers:        bool,
    pub disable_exponential_numbers: bool,
    pub disable_regex_check:        bool,
    pub decimal_separator:          char,        // default: '.'
    pub numeric_separator:          Option<char>,
    pub parenthetical_negatives:    bool,
    pub null_char:                  Option<char>,
    pub escape_char:                char,        // default: '\\'
    pub disable_markdown_support:   bool,
    pub isolated_tables:            bool,
    pub header:                     Vec<(String, String)>,  // preserved for round-trip
    pub type_aliases:               Vec<(String, FieldType)>,
}
```

`Config` is typically read from the source document. You can build one manually and pass it via `Tables::single` when serializing from scratch:

```rust
let mut config = Config::default();
config.delimiters = vec!['|', ';', ':'];
let tables = Tables::single(rows, config);
ssv::to_string(&tables)?;
```

## Rust ↔ SSV type mapping

| Rust type                     | SSV type                                  |
| ----------------------------- | ----------------------------------------- |
| `String`                      | `string`                                  |
| `bool`                        | `bool`                                    |
| `i32`                         | `int`                                     |
| `i8` / `i16` / `i64` / `i128` | `int8` / `int16` / `int64` / `int128`     |
| `usize`                       | `uint`                                    |
| `u8` / `u16` / `u64` / `u128` | `uint8` / `uint16` / `uint64` / `uint128` |
| `f32`                         | `float`                                   |
| `f64`                         | `float64`                                 |
| `Option<T>`                   | `T?`                                      |
| `Vec<T>`                      | `T[]`                                     |
| `(A, B)` … `(A, …, H)`        | `[A, B]` … `[A, …, H]`                    |

Tuples are supported up to arity 20. All element types must implement `SsvType`.

## Regex custom types

The SSV `#! TYPE name = /pattern/` directive is supported. Patterns use **RE2 semantics** (the `regex` crate) with Unicode enabled. The format spec's cross-parser safety check (`DISABLE_REGEX_CHECK`) exists to flag JS/PCRE-only features; disabling it in a document won't make those features work here — they'll fail at parse time if the pattern isn't valid RE2.

## Errors

All public functions return `Result<_, ssv::Error>`. `Error` implements `std::error::Error` and `Display`.

| Variant                   | When                                                         |
| ------------------------- | ------------------------------------------------------------ |
| `IllegalDelimiter`        | Delimiter character is forbidden (alphanumeric, `\`, `#`, …) |
| `IllegalPrimaryDelimiter` | Primary delimiter is `:`, `,`, `[`, or `]`                   |
| `EmptyDelimiterList`      | `#! DELIMITERS` with no characters                           |
| `InvalidHeader`           | Malformed header line                                        |
| `UnknownType`             | Unrecognised type name in header                             |
| `UnknownField`            | Struct field not present in the parsed header                |
| `ConversionError`         | Value cannot be parsed as its declared type                  |
| `UnescapedDelimiter`      | Primitive field contains a bare delimiter character          |
| `UnknownEscapeSequence`   | `\X` where `X` is not a recognised escape                    |
| `NotEnoughDelimiters`     | Nesting depth exceeds the number of declared delimiters      |
| `TooManyFields`           | Data row has more non-empty fields than the header           |
| `Io`                      | File read/write failure                                      |
