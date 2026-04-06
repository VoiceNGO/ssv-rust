use crate::delimiters::DEFAULT_DELIMITERS;

#[derive(Debug, Clone)]
pub struct Config {
    pub delimiters: Vec<char>,
    pub disable_binary_numbers: bool,
    pub disable_octal_numbers: bool,
    pub disable_hex_numbers: bool,
    pub disable_exponential_numbers: bool,
    pub decimal_separator: char,
    pub numeric_separator: Option<char>,
    pub parenthetical_negatives: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            delimiters: DEFAULT_DELIMITERS.to_vec(),
            disable_binary_numbers: false,
            disable_octal_numbers: false,
            disable_hex_numbers: false,
            disable_exponential_numbers: false,
            decimal_separator: '.',
            numeric_separator: None,
            parenthetical_negatives: false,
        }
    }
}
