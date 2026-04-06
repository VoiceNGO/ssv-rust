use crate::error::Error;

/// Split `s` on `delimiter`, skipping `\<delimiter>`.
/// Does not process any other escape sequences — they pass through raw.
/// Returns slices into the original string.
pub fn split_on(s: &str, delimiter: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut iter = s.char_indices();
    while let Some((i, c)) = iter.next() {
        if c == '\\' {
            iter.next(); // skip escaped character
        } else if c == delimiter {
            parts.push(&s[start..i]);
            start = i + delimiter.len_utf8();
        }
    }
    parts.push(&s[start..]);
    parts
}

/// Process all escape sequences in a terminal primitive value and trim
/// structural (non-escaped) leading/trailing whitespace.
///
/// Recognised escapes:
///   `\\` → `\`
///   `\n` → newline
///   `\ ` → space  (preserved even at leading/trailing position)
///   `\t` → tab    (preserved even at leading/trailing position)
///   `\X` for any X in `delimiters` → X
///   anything else → throws
///
/// Structural whitespace (unescaped spaces/tabs) is trimmed from both ends.
pub fn unescape(s: &str, delimiters: &[char]) -> Result<String, Error> {
    // Trim leading structural whitespace.
    // `\` is not whitespace, so any escape at the start stops the trim.
    let s = s.trim_start_matches(|c: char| c == ' ' || c == '\t');

    let mut out = String::with_capacity(s.len());
    // Accumulates unescaped trailing whitespace; flushed when a non-ws char
    // follows, discarded at end-of-string (structural trailing whitespace).
    let mut pending_ws = String::new();
    let mut chars = s.chars();

    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let escaped = match chars.next() {
                    Some('\\') => '\\',
                    Some('n') => '\n',
                    Some(' ') => ' ',
                    Some('t') => '\t',
                    Some(d) if delimiters.contains(&d) => d,
                    Some(other) => return Err(Error::UnknownEscapeSequence(other)),
                    None => return Err(Error::UnknownEscapeSequence('\\')),
                };
                out.push_str(&pending_ws);
                pending_ws.clear();
                out.push(escaped);
            }
            ' ' | '\t' => pending_ws.push(c),
            c => {
                out.push_str(&pending_ws);
                pending_ws.clear();
                out.push(c);
            }
        }
    }
    // pending_ws is discarded — trailing structural whitespace.
    Ok(out)
}

/// Check that `s` contains no unescaped character from `remaining`.
/// `remaining` should be `delimiters[depth..]`.
pub fn check_no_remaining_delimiters(
    s: &str,
    field_name: &str,
    remaining: &[char],
) -> Result<(), Error> {
    if remaining.is_empty() {
        return Ok(());
    }
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            chars.next(); // skip escaped char
        } else if remaining.contains(&c) {
            return Err(Error::UnescapedDelimiter {
                field: field_name.to_string(),
                value: s.to_string(),
                delimiter: c,
            });
        }
    }
    Ok(())
}

/// Escape a string value for serialization.
/// Escapes: `\`, newline, all delimiter characters, and any leading/trailing
/// spaces or tabs (so they survive the parser's structural whitespace trim).
pub fn escape_value(s: &str, delimiters: &[char]) -> String {
    // Byte offsets of structural whitespace boundaries.
    let leading = s.len() - s.trim_start_matches(|c: char| c == ' ' || c == '\t').len();
    let trailing_start = s.trim_end_matches(|c: char| c == ' ' || c == '\t').len();

    let mut out = String::with_capacity(s.len() + 8);
    for (i, c) in s.char_indices() {
        let at_edge = i < leading || i >= trailing_start;
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            ' ' if at_edge => out.push_str("\\ "),
            '\t' if at_edge => out.push_str("\\t"),
            c if delimiters.contains(&c) => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}
