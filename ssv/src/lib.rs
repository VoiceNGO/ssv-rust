pub mod config;
pub mod delimiters;
pub mod error;
pub mod escape;
pub mod header;
pub mod parser;
pub mod serializer;
pub mod traits;
pub mod types;

pub use config::Config;
pub use error::Error;
pub use traits::{FromRow, SsvType, ToRow};
pub use types::{FieldType, Value};
pub use ssv_derive::{FromRow, ToRow};

use std::{
    fs,
    path::Path,
};

// ── Public API ────────────────────────────────────────────────────────────────

/// Parse SSV text into `(Vec<T>, Config)`.
/// Delimiter configuration is read from the optional `# DELIMITERS` comment
/// in the source; absent → default `['|', ';']`.
pub fn from_str<T: FromRow>(src: &str) -> Result<(Vec<T>, Config), Error> {
    parser::parse_str(src)
}

/// Read a file and parse its contents into `(Vec<T>, Config)`.
pub fn from_file<T: FromRow>(path: impl AsRef<Path>) -> Result<(Vec<T>, Config), Error> {
    let src = fs::read_to_string(path)?;
    from_str(&src)
}

/// Serialize a `(Vec<T>, Config)` pair to an SSV string (DELIMITERS comment +
/// header + data rows).
///
/// `to_string(from_str(src)?)` is a valid round-trip idiom.
pub fn to_string<T: ToRow>(data: &(Vec<T>, Config)) -> Result<String, Error> {
    let (rows, config) = data;
    Ok(serializer::serialize_rows(rows, config))
}

/// Serialize a `(Vec<T>, Config)` pair and write to a file.
pub fn to_file<T: ToRow>(
    path: impl AsRef<Path>,
    data: &(Vec<T>, Config),
) -> Result<(), Error> {
    let content = to_string(data)?;
    fs::write(path, content)?;
    Ok(())
}
