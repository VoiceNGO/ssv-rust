use std::collections::HashMap;
use std::ops::Index;

use crate::config::Config;

/// A single parsed SSV table: optional name, rows, and the config snapshot
/// that was active when this table was parsed.
#[derive(Debug)]
pub struct Table<T> {
    pub name: Option<String>,
    pub rows: Vec<T>,
    pub config: Config,
}

/// All tables parsed from an SSV document.
///
/// Supports both indexed access (`tables[0]`) and named access (`tables["friends"]`).
#[derive(Debug)]
pub struct Tables<T> {
    pub tables: Vec<Table<T>>,
    /// Maps table names to their index in `tables`.
    pub named: HashMap<String, usize>,
}

impl<T> Tables<T> {
    /// Construct a single-table `Tables` from a rows vec and config.
    /// The table is unnamed.
    pub fn single(rows: Vec<T>, config: Config) -> Self {
        Tables {
            tables: vec![Table { name: None, rows, config }],
            named: HashMap::new(),
        }
    }

    /// Look up a named table.  Returns `None` if no table has that name.
    pub fn get(&self, name: &str) -> Option<&Table<T>> {
        self.named.get(name).map(|&i| &self.tables[i])
    }

    /// Consume this `Tables` and return the first table's rows and config.
    /// Panics if there are no tables (which should never happen after a
    /// successful parse).
    pub fn into_first(self) -> (Vec<T>, Config) {
        let t = self.tables.into_iter().next().expect("Tables is empty");
        (t.rows, t.config)
    }
}

// ── Index impls ───────────────────────────────────────────────────────────────

impl<T> Index<usize> for Tables<T> {
    type Output = Table<T>;
    fn index(&self, i: usize) -> &Table<T> {
        &self.tables[i]
    }
}

impl<T> Index<&str> for Tables<T> {
    type Output = Table<T>;
    /// Panics if no table with the given name exists.
    fn index(&self, name: &str) -> &Table<T> {
        let i = self.named[name];
        &self.tables[i]
    }
}
