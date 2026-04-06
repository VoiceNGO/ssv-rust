use crate::delimiters::DEFAULT_DELIMITERS;
use crate::types::FieldType;

#[derive(Debug, Clone)]
pub struct Config {
    // ── Parsed / typed settings ───────────────────────────────────────────────
    pub delimiters: Vec<char>,
    pub disable_binary_numbers: bool,
    pub disable_octal_numbers: bool,
    pub disable_hex_numbers: bool,
    pub disable_exponential_numbers: bool,
    /// When true, regex type aliases are not checked for features unsupported
    /// by parsers other than Rust.  Set via `#! DISABLE_REGEX_CHECK`.
    pub disable_regex_check: bool,
    pub decimal_separator: char,
    pub numeric_separator: Option<char>,
    pub parenthetical_negatives: bool,
    /// The character that, when it is the sole content of a field, represents null.
    /// Set via `#! NULL X`.  `None` means null is not enabled for this document.
    pub null_char: Option<char>,
    /// The escape character used in data values.  Default `\`.
    /// Changed via `#! ESCAPE_CHARACTER X`.
    pub escape_char: char,
    /// When true, lines consisting only of the primary delimiter, whitespace,
    /// and `-` are NOT silently skipped.  Set via `#! DISABLE-MARKDOWN-SUPPORT`.
    pub disable_markdown_support: bool,
    /// When true, each table in a multi-table file is treated as an independent
    /// document: any parser comment after a table header resets all settings to
    /// their defaults (except `isolated_tables` itself).
    /// Set via `#! ISOLATED_TABLES`.
    pub isolated_tables: bool,

    // ── Round-trip preservation ───────────────────────────────────────────────
    /// Named header columns in document order.
    /// Each entry is `(field_name, raw_type_annotation)` where the annotation
    /// is everything after the `:` in the header column, trimmed — e.g.
    /// `("wins", "int=0")` or `("name", "string?")`.
    /// When non-empty, `serialize_rows` reconstructs the header from this map
    /// so that type annotations (defaults, nullable markers, etc.) are preserved
    /// exactly rather than re-generated from the Rust type.
    pub header: Vec<(String, String)>,

    /// Type aliases declared via `#! TYPE name = [T1, T2]` or `#! TYPE name = primtype`.
    /// Accumulated in document order; later aliases may reference earlier ones.
    pub type_aliases: Vec<(String, FieldType)>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            delimiters: DEFAULT_DELIMITERS.to_vec(),
            disable_binary_numbers: false,
            disable_octal_numbers: false,
            disable_hex_numbers: false,
            disable_exponential_numbers: false,
            disable_regex_check: false,
            decimal_separator: '.',
            numeric_separator: None,
            parenthetical_negatives: false,
            null_char: None,
            escape_char: '\\',
            disable_markdown_support: false,
            isolated_tables: false,
            header: Vec::new(),
            type_aliases: Vec::new(),
        }
    }
}

impl Config {
    /// Look up the raw type annotation for a named header column.
    /// Returns `None` if no column with that name was parsed from the source.
    pub fn get_field_annotation(&self, name: &str) -> Option<&str> {
        self.header
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}
