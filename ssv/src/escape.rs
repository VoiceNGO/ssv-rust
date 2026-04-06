use crate::{config::Config, error::Error};

/// Split `s` on `delimiter`, skipping `config.escape_char<any>`.
/// Does not process any other escape sequences — they pass through raw.
/// Returns slices into the original string.
pub fn split_on<'a>(s: &'a str, delimiter: char, config: &Config) -> Vec<&'a str> {
    let escape_char = config.escape_char;
    let mut parts = Vec::new();
    let mut start = 0;
    let mut iter = s.char_indices();
    while let Some((i, c)) = iter.next() {
        if c == escape_char {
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
/// Recognised escapes (using `config.escape_char` in place of the default `\`):
///   `<esc><esc>` → `<esc>`
///   `<esc>n`     → newline
///   `<esc> `     → space  (preserved even at leading/trailing position)
///   `<esc>t`     → tab    (preserved even at leading/trailing position)
///   `<esc>#`     → `#`
///   `<esc>X` for any X in `config.delimiters` → X
///   anything else → throws
///
/// Structural whitespace (unescaped spaces/tabs) is trimmed from both ends.
pub fn unescape(s: &str, config: &Config) -> Result<String, Error> {
    let escape_char = config.escape_char;
    let delimiters = &config.delimiters;

    // Trim leading structural whitespace.
    let s = s.trim_start_matches(|c: char| c == ' ' || c == '\t');

    let mut out = String::with_capacity(s.len());
    // Accumulates unescaped trailing whitespace; flushed when a non-ws char
    // follows, discarded at end-of-string (structural trailing whitespace).
    let mut pending_ws = String::new();
    let mut chars = s.chars();

    while let Some(c) = chars.next() {
        if c == escape_char {
            let escaped = match chars.next() {
                Some(x) if x == escape_char => x,
                Some('n') => '\n',
                Some(' ') => ' ',
                Some('t') => '\t',
                Some('#') => '#',
                Some(d) if delimiters.contains(&d) => d,
                Some(other) => return Err(Error::UnknownEscapeSequence(other)),
                None => return Err(Error::UnknownEscapeSequence(escape_char)),
            };
            out.push_str(&pending_ws);
            pending_ws.clear();
            out.push(escaped);
        } else {
            match c {
                ' ' | '\t' => pending_ws.push(c),
                c => {
                    out.push_str(&pending_ws);
                    pending_ws.clear();
                    out.push(c);
                }
            }
        }
    }
    // pending_ws is discarded — trailing structural whitespace.
    Ok(out)
}

/// Check that `s` contains no unescaped character from `remaining`.
/// `remaining` should be `config.delimiters[depth..]`.
pub fn check_no_remaining_delimiters(
    s: &str,
    field_name: &str,
    remaining: &[char],
    config: &Config,
) -> Result<(), Error> {
    if remaining.is_empty() {
        return Ok(());
    }
    let escape_char = config.escape_char;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == escape_char {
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
/// Escapes: `config.escape_char`, newline, all delimiter characters, and any
/// leading/trailing spaces or tabs (so they survive the parser's structural
/// whitespace trim).
pub fn escape_value(s: &str, config: &Config) -> String {
    let escape_char = config.escape_char;
    let delimiters = &config.delimiters;

    // Byte offsets of structural whitespace boundaries.
    let leading = s.len() - s.trim_start_matches(|c: char| c == ' ' || c == '\t').len();
    let trailing_start = s.trim_end_matches(|c: char| c == ' ' || c == '\t').len();

    let mut out = String::with_capacity(s.len() + 8);
    for (i, c) in s.char_indices() {
        let at_edge = i < leading || i >= trailing_start;
        if c == escape_char {
            out.push(escape_char);
            out.push(escape_char);
        } else if c == '\n' {
            out.push(escape_char);
            out.push('n');
        } else if c == ' ' && at_edge {
            out.push(escape_char);
            out.push(' ');
        } else if c == '\t' && at_edge {
            out.push(escape_char);
            out.push('t');
        } else if delimiters.contains(&c) {
            out.push(escape_char);
            out.push(c);
        } else {
            out.push(c);
        }
    }
    out
}
