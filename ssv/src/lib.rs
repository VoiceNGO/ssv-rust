pub mod config;
pub mod delimiters;
pub mod error;
pub mod escape;
pub mod header;
pub mod parser;
pub mod serializer;
pub mod tables;
pub mod traits;
pub mod types;

pub use config::Config;
pub use error::Error;
pub use ssv_derive::{FromRow, SsvType, ToRow};
pub use tables::{Table, Tables};
pub use traits::{FromRow, SsvType, ToRow};
pub use types::{FieldType, Value};

use std::{fs, path::Path};

// ── Public API ────────────────────────────────────────────────────────────────

/// Parse SSV text into a [`Tables<T>`].
///
/// Handles single-table and multi-table documents.  Each table's delimiter and
/// other parser-comment configuration is read from the source.
pub fn from_str<T: FromRow>(src: &str) -> Result<Tables<T>, Error> {
    parser::parse_str(src)
}

/// Read a file and parse its contents into a [`Tables<T>`].
pub fn from_file<T: FromRow>(path: impl AsRef<Path>) -> Result<Tables<T>, Error> {
    let src = fs::read_to_string(path)?;
    from_str(&src)
}

/// Serialize a [`Tables<T>`] to an SSV string.
///
/// Config directives are only emitted when they differ from the previous
/// table's config.  `from_str(to_string(tables)?)` is a valid round-trip.
pub fn to_string<T: ToRow>(tables: &Tables<T>) -> Result<String, Error> {
    Ok(serializer::serialize_tables(tables))
}

/// Serialize a [`Tables<T>`] and write to a file.
pub fn to_file<T: ToRow>(path: impl AsRef<Path>, tables: &Tables<T>) -> Result<(), Error> {
    let content = to_string(tables)?;
    fs::write(path, content)?;
    Ok(())
}
