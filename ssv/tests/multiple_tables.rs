/// Tests for multi-table SSV documents: #! TABLE, ISOLATED_TABLES, and
/// config inheritance between tables.

use ssv::{from_str, to_string, Config, Error, FromRow, SsvType, Tables};
use ssv::types::Value;

// ── Helpers ───────────────────────────────────────────────────────────────────

#[derive(Debug, PartialEq, Clone, ssv::FromRow, ssv::ToRow)]
struct Person {
    name: String,
    age:  i32,
}

#[derive(Debug, PartialEq, Clone, ssv::FromRow, ssv::ToRow)]
struct Color {
    color: String,
}

fn person(name: &str, age: i32) -> Person { Person { name: name.into(), age } }
fn color(c: &str) -> Color { Color { color: c.into() } }

// ── Basic multi-table parsing ─────────────────────────────────────────────────

#[test]
fn two_named_tables() {
    let src = r#"
#! TABLE people
name:string | age:int
Alice | 30
Bob   | 25

#! TABLE colors
color:string
red
green
"#;
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables.tables.len(), 2);
    assert_eq!(tables["people"].name.as_deref(), Some("people"));
    assert_eq!(tables["colors"].name.as_deref(), Some("colors"));
    assert_eq!(tables[0].rows, vec![person("Alice", 30), person("Bob", 25)]);
}

#[test]
fn table_named_lookup() {
    let src = "#! TABLE foo\nname:string\nAlice\n\n#! TABLE bar\nname:string\nBob\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables["foo"].rows[0].name, "Alice");
    assert_eq!(tables["bar"].rows[0].name, "Bob");
    // get() returns Option
    assert!(tables.get("foo").is_some());
    assert!(tables.get("baz").is_none());
}

#[test]
fn first_table_unnamed() {
    let src = "name:string | age:int\nAlice | 30\n\n#! TABLE colors\ncolor:string\nred\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables[0].name, None);
    assert_eq!(tables[1].name.as_deref(), Some("colors"));
}

#[test]
fn any_directive_after_header_starts_new_table() {
    // A #! DELIMITERS after a header triggers a new table — no explicit TABLE needed.
    let src = "name:string | age:int\nAlice | 30\n#! DELIMITERS | ;\nname:string | age:int\nBob | 25\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables.tables.len(), 2);
    assert_eq!(tables[0].rows[0].name, "Alice");
    assert_eq!(tables[1].rows[0].name, "Bob");
}

#[test]
fn unnamed_table_marker_starts_new_table() {
    // #! TABLE without a name still triggers a new table.
    let src = "name:string | age:int\nAlice | 30\n#! TABLE\nname:string | age:int\nBob | 25\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables.tables.len(), 2);
    assert_eq!(tables[1].rows[0].name, "Bob");
    assert_eq!(tables[1].name, None);
}

// ── Config inheritance (non-isolated) ─────────────────────────────────────────

#[test]
fn config_inherits_delimiters_across_tables() {
    // Table 1 sets custom delimiters; table 2 inherits them.
    let src = "#! DELIMITERS ~ ;\nname:string~age:int\nAlice~30\n#! TABLE t2\nname:string~age:int\nBob~25\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables.tables.len(), 2);
    assert_eq!(tables[0].config.delimiters[0], '~');
    assert_eq!(tables[1].config.delimiters[0], '~');
    assert_eq!(tables[1].rows[0].name, "Bob");
}

#[test]
fn delimiters_can_be_overridden_per_table() {
    // Table 2 overrides the delimiter set by table 1.
    let src = "#! DELIMITERS ~ ;\nname:string~age:int\nAlice~30\n#! DELIMITERS | ;\nname:string | age:int\nBob | 25\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables.tables.len(), 2);
    assert_eq!(tables[0].config.delimiters[0], '~');
    assert_eq!(tables[1].config.delimiters[0], '|');
    assert_eq!(tables[1].rows[0].name, "Bob");
}

#[test]
fn type_aliases_accumulate_across_tables() {
    #[derive(Debug, PartialEq, Clone)]
    struct Row { n: i32 }
    impl FromRow for Row {
        fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
            let mut n = 0i32;
            for (k, v) in fields {
                if *k == "n" { n = <i32 as SsvType>::from_value(v.clone())?; }
            }
            Ok(Row { n })
        }
    }
    // TYPE alias declared before table 1; table 2 can use it too.
    let src = "#! TYPE myint = int\nn:myint\n42\n#! TABLE t2\nn:myint\n7\n";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].rows[0].n, 42);
    assert_eq!(tables[1].rows[0].n, 7);
    // Both tables have the alias in their config snapshot.
    assert!(tables[1].config.type_aliases.iter().any(|(name, _)| name == "myint"));
}

// ── ISOLATED_TABLES ───────────────────────────────────────────────────────────

#[test]
fn isolated_tables_resets_delimiters() {
    // Table 1 uses custom delimiters; table 2 resets to defaults.
    let src = "#! ISOLATED_TABLES\n#! DELIMITERS ~ ;\nname:string~age:int\nAlice~30\n#! DELIMITERS | ;\nname:string | age:int\nBob | 25\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables.tables.len(), 2);
    assert_eq!(tables[0].config.delimiters[0], '~');
    // Table 2's config was reset; the #! DELIMITERS directive after the header
    // applied to the fresh config.
    assert_eq!(tables[1].config.delimiters[0], '|');
}

#[test]
fn isolated_tables_flag_persists() {
    let src = "#! ISOLATED_TABLES\nname:string\nAlice\n#! TABLE t2\nname:string\nBob\n";
    let tables = from_str::<Person>(src).unwrap();
    assert!(tables[0].config.isolated_tables);
    assert!(tables[1].config.isolated_tables);
}

#[test]
fn isolated_tables_resets_type_aliases() {
    #[derive(Debug, PartialEq, Clone)]
    struct Row { n: i32 }
    impl FromRow for Row {
        fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error> {
            let mut n = 0i32;
            for (k, v) in fields {
                if *k == "n" { n = <i32 as SsvType>::from_value(v.clone())?; }
            }
            Ok(Row { n })
        }
    }
    // Alias defined for table 1 should NOT be visible to table 2 in isolated mode.
    let src = "#! ISOLATED_TABLES\n#! TYPE myint = int\nn:myint\n42\n#! TABLE t2\nn:int\n7\n";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].rows[0].n, 42);
    assert_eq!(tables[1].rows[0].n, 7);
    assert!(!tables[1].config.type_aliases.iter().any(|(name, _)| name == "myint"));
}

// ── Serialization of multiple tables ─────────────────────────────────────────

#[test]
fn serialize_two_named_tables() {
    let src = "#! TABLE people\nname:string | age:int\nAlice | 30\n#! TABLE colors\ncolor:string\nred\n";
    let tables = from_str::<Person>(src).unwrap();
    // Re-serializing should produce a round-trippable document.
    let out = to_string(&tables).unwrap();
    assert!(out.contains("#! TABLE people"), "missing TABLE people: {out}");
    assert!(out.contains("#! TABLE colors"), "missing TABLE colors: {out}");
}

#[test]
fn serialize_does_not_repeat_shared_delimiters() {
    // Two tables, same delimiters.  The second table should NOT re-emit DELIMITERS.
    let src = "name:string | age:int\nAlice | 30\n#! TABLE t2\nname:string | age:int\nBob | 25\n";
    let tables = from_str::<Person>(src).unwrap();
    let out = to_string(&tables).unwrap();
    let delim_count = out.matches("#! DELIMITERS").count();
    assert_eq!(delim_count, 1, "expected 1 DELIMITERS line, got {}:\n{}", delim_count, out);
}

#[test]
fn serialize_emits_delimiters_when_changed() {
    // Table 2 has different delimiters — must be re-emitted.
    let src = "#! DELIMITERS ~ ;\nname:string~age:int\nAlice~30\n#! DELIMITERS | ;\nname:string | age:int\nBob | 25\n";
    let tables = from_str::<Person>(src).unwrap();
    let out = to_string(&tables).unwrap();
    let delim_count = out.matches("#! DELIMITERS").count();
    assert_eq!(delim_count, 2, "expected 2 DELIMITERS lines:\n{}", out);
}

#[test]
fn multi_table_round_trip() {
    let src = "#! TABLE people\nname:string | age:int\nAlice | 30\nBob | 25\n#! TABLE people2\nname:string | age:int\nCarol | 40\n";
    let tables = from_str::<Person>(src).unwrap();
    let out = to_string(&tables).unwrap();
    let tables2 = from_str::<Person>(&out).unwrap();
    assert_eq!(tables2.tables.len(), 2);
    assert_eq!(tables2["people"].rows, tables["people"].rows);
    assert_eq!(tables2["people2"].rows, tables["people2"].rows);
}

#[test]
fn isolated_tables_serialize_emits_full_config_each_table() {
    // In isolated mode each table is self-contained; every table emits its own directives.
    let tables = {
        let mut t1_config = Config::default();
        t1_config.isolated_tables = true;
        let mut tables: Tables<Person> = Tables {
            tables: vec![
                ssv::Table {
                    name: Some("t1".into()),
                    rows: vec![person("Alice", 30)],
                    config: t1_config.clone(),
                    pre_comments: vec![],
                    inline_comments: Default::default(),
                    trailing_comments: vec![],
                },
                ssv::Table {
                    name: Some("t2".into()),
                    rows: vec![person("Bob", 25)],
                    config: t1_config,
                    pre_comments: vec![],
                    inline_comments: Default::default(),
                    trailing_comments: vec![],
                },
            ],
            named: [("t1".to_string(), 0usize), ("t2".to_string(), 1usize)]
                .into_iter()
                .collect(),
        };
        tables
    };
    let out = to_string(&tables).unwrap();
    // Each table should have its own DELIMITERS since isolated mode treats them independently.
    let delim_count = out.matches("#! DELIMITERS").count();
    assert_eq!(delim_count, 2, "isolated tables should each emit DELIMITERS:\n{}", out);
    // ISOLATED_TABLES only emitted once (on the first table).
    assert_eq!(out.matches("#! ISOLATED_TABLES").count(), 1);
}

// ── Single-table doc still works as before ────────────────────────────────────

#[test]
fn single_table_into_first() {
    let src = "name:string | age:int\nAlice | 30\nBob | 25\n";
    let (rows, _config) = from_str::<Person>(src).unwrap().into_first();
    assert_eq!(rows, vec![person("Alice", 30), person("Bob", 25)]);
}

#[test]
fn tables_index_usize() {
    let src = "name:string | age:int\nAlice | 30\n#! TABLE t2\nname:string | age:int\nBob | 25\n";
    let tables = from_str::<Person>(src).unwrap();
    assert_eq!(tables[0].rows[0].name, "Alice");
    assert_eq!(tables[1].rows[0].name, "Bob");
}
