use crate::error::Error;
use std::collections::HashSet;

pub const DEFAULT_DELIMITERS: &[char] = &['|', ';'];

pub fn validate(delimiters: &[char], escape_char: char) -> Result<(), Error> {
    if delimiters.is_empty() {
        return Err(Error::EmptyDelimiterList);
    }
    let mut seen = HashSet::new();
    for &c in delimiters {
        if !seen.insert(c) {
            return Err(Error::InvalidHeader(format!(
                "duplicate delimiter {:?} in DELIMITERS line",
                c
            )));
        }
        if c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || c == escape_char || c == '#' {
            return Err(Error::IllegalDelimiter(c));
        }
    }
    let primary = delimiters[0];
    if matches!(primary, ':' | ',' | '[' | ']') {
        return Err(Error::IllegalPrimaryDelimiter(primary));
    }
    Ok(())
}
