use crate::delimiters::DEFAULT_DELIMITERS;

#[derive(Debug, Clone)]
pub struct Config {
    pub delimiters: Vec<char>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            delimiters: DEFAULT_DELIMITERS.to_vec(),
        }
    }
}
