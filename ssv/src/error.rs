use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// A delimiter character is illegal (whitespace, a-z, A-Z, 0-9, `\`, `#`)
    IllegalDelimiter(char),
    /// delimiter[0] may not be `:`, `,`, `[`, or `]`
    IllegalPrimaryDelimiter(char),
    /// Need at least one delimiter
    EmptyDelimiterList,
    /// An unknown escape sequence was encountered, e.g. `\p`
    UnknownEscapeSequence(char),
    /// A field value could not be converted to the declared type
    ConversionError {
        field: String,
        value: String,
        expected: String,
    },
    /// Header is malformed
    InvalidHeader(String),
    /// A type name in the header is unknown
    UnknownType(String),
    /// The struct field does not exist in the parsed header
    UnknownField(String),
    /// Row has more fields than the header declared (after trailing empty fields are dropped)
    TooManyFields {
        row: usize,
        expected: usize,
        got: usize,
    },
    /// A primitive value contains an unescaped delimiter character
    UnescapedDelimiter {
        field: String,
        value: String,
        delimiter: char,
    },
    /// Not enough delimiters provided for the nesting depth of a composite type
    NotEnoughDelimiters { depth: usize, available: usize },
    /// I/O error from file operations
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::IllegalDelimiter(c) => write!(f, "illegal delimiter: {:?}", c),
            Error::IllegalPrimaryDelimiter(c) => write!(
                f,
                "illegal primary delimiter: {:?} (may not be ':', ',', '[', or ']')",
                c
            ),
            Error::EmptyDelimiterList => write!(f, "delimiter list must not be empty"),
            Error::UnknownEscapeSequence(c) => write!(f, "unknown escape sequence: \\{}", c),
            Error::ConversionError {
                field,
                value,
                expected,
            } => write!(
                f,
                "field {:?}: cannot convert {:?} to {}",
                field, value, expected
            ),
            Error::InvalidHeader(msg) => write!(f, "invalid header: {}", msg),
            Error::UnknownType(t) => write!(f, "unknown type: {:?}", t),
            Error::UnknownField(name) => write!(f, "unknown field in header: {:?}", name),
            Error::TooManyFields { row, expected, got } => {
                write!(f, "row {}: expected {} fields, got {}", row, expected, got)
            }
            Error::UnescapedDelimiter {
                field,
                value,
                delimiter,
            } => write!(
                f,
                "field {:?}: value {:?} contains unescaped delimiter {:?}",
                field, value, delimiter
            ),
            Error::NotEnoughDelimiters { depth, available } => write!(
                f,
                "nesting depth {} requires {} delimiters, only {} available",
                depth,
                depth + 1,
                available
            ),
            Error::Io(e) => write!(f, "I/O error: {}", e),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl Error {
    /// Set the field name on a ConversionError (no-op on other variants).
    pub fn with_field(self, name: &str) -> Self {
        match self {
            Error::ConversionError {
                value, expected, ..
            } => Error::ConversionError {
                field: name.to_string(),
                value,
                expected,
            },
            other => other,
        }
    }
}
