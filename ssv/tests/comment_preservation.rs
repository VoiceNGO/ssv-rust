/// Tests for round-trip comment preservation.

use ssv::{from_str, to_string};

#[derive(Debug, PartialEq, ssv::FromRow, ssv::ToRow)]
struct Row {
    name: String,
    age: i32,
}

// ── Pre-table comments ────────────────────────────────────────────────────────

#[test]
fn pre_comments_preserved_on_single_table() {
    let src = "\
# This is a description
# of the table
name:string | age:int
Alice | 30
Bob | 25
";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].pre_comments, vec!["# This is a description", "# of the table"]);
}

#[test]
fn blank_lines_before_header_preserved_as_empty_strings() {
    let src = "\
# Top comment

name:string | age:int
Alice | 30
";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].pre_comments, vec!["# Top comment", ""]);
}

#[test]
fn pre_comments_emitted_before_table_header_on_serialize() {
    let src = "\
# Description line
name:string | age:int
Alice | 30
";
    let tables = from_str::<Row>(src).unwrap();
    let out = to_string(&tables).unwrap();
    assert!(out.starts_with("# Description line\n"), "got: {:?}", out);
}

// ── Inline comments ───────────────────────────────────────────────────────────

#[test]
fn inline_comment_before_first_row() {
    let src = "\
name:string | age:int
# First row
Alice | 30
Bob | 25
";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].inline_comments.get(&0), Some(&vec!["# First row".to_string()]));
    assert!(tables[0].inline_comments.get(&1).is_none());
}

#[test]
fn inline_comment_between_rows() {
    let src = "\
name:string | age:int
Alice | 30
# Second row below
Bob | 25
";
    let tables = from_str::<Row>(src).unwrap();
    assert!(tables[0].inline_comments.get(&0).is_none());
    assert_eq!(tables[0].inline_comments.get(&1), Some(&vec!["# Second row below".to_string()]));
}

#[test]
fn multiple_inline_comments_before_a_row() {
    let src = "\
name:string | age:int
# Comment A
# Comment B
Alice | 30
";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(
        tables[0].inline_comments.get(&0),
        Some(&vec!["# Comment A".to_string(), "# Comment B".to_string()])
    );
}

// ── Trailing comments ─────────────────────────────────────────────────────────

#[test]
fn trailing_comments_after_last_row() {
    let src = "\
name:string | age:int
Alice | 30
# End of data
# More trailing info
";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].trailing_comments, vec!["# End of data", "# More trailing info"]);
}

#[test]
fn blank_trailing_line_preserved() {
    let src = "\
name:string | age:int
Alice | 30

";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].trailing_comments, vec![""]);
}

// ── Round-trip ────────────────────────────────────────────────────────────────

#[test]
fn round_trip_preserves_pre_and_inline_and_trailing_comments() {
    let src = "\
# Header comment
name:string | age:int
# Before Alice
Alice | 30
# Before Bob
Bob | 25
# After last row
";
    let tables = from_str::<Row>(src).unwrap();
    let out = to_string(&tables).unwrap();

    // The serialized output should contain all the comments in order.
    assert!(out.contains("# Header comment\n"), "missing header comment: {:?}", out);
    assert!(out.contains("# Before Alice\n"), "missing alice comment: {:?}", out);
    assert!(out.contains("# Before Bob\n"), "missing bob comment: {:?}", out);
    assert!(out.contains("# After last row\n"), "missing trailing comment: {:?}", out);

    // Check ordering: header comment before directives/header, alice comment before alice row, etc.
    let header_pos = out.find("# Header comment").unwrap();
    let delimiters_pos = out.find("#! DELIMITERS").unwrap();
    let alice_comment_pos = out.find("# Before Alice").unwrap();
    let alice_row_pos = out.find("Alice").unwrap();
    let bob_comment_pos = out.find("# Before Bob").unwrap();
    let bob_row_pos = out.find("Bob").unwrap();
    let trailing_pos = out.find("# After last row").unwrap();

    assert!(header_pos < delimiters_pos, "pre_comment should precede directives");
    assert!(alice_comment_pos < alice_row_pos, "alice comment should precede alice row");
    assert!(bob_comment_pos < bob_row_pos, "bob comment should precede bob row");
    assert!(bob_row_pos < trailing_pos, "trailing comment should follow last row");
}

// ── Leftover comments (deleted rows) ─────────────────────────────────────────

#[test]
fn leftover_inline_comments_emitted_at_end() {
    let src = "\
name:string | age:int
# Before Alice
Alice | 30
# Before Bob (will be deleted)
Bob | 25
";
    let mut tables = from_str::<Row>(src).unwrap();
    // Delete Bob (row index 1).
    tables.tables[0].rows.truncate(1);

    let out = to_string(&tables).unwrap();
    // The comment for the deleted row should still appear, at the end.
    assert!(out.contains("# Before Bob (will be deleted)\n"), "got: {:?}", out);
    let alice_pos = out.find("Alice").unwrap();
    let leftover_pos = out.find("# Before Bob (will be deleted)").unwrap();
    assert!(alice_pos < leftover_pos, "leftover comment should be after the last row");
}

// ── Multi-table ───────────────────────────────────────────────────────────────

#[test]
fn pre_comments_preserved_per_table_in_multi_table() {
    let src = "\
# Table 1 comment
name:string | age:int
Alice | 30
#! TABLE second
# Table 2 comment
name:string | age:int
Bob | 25
";
    let tables = from_str::<Row>(src).unwrap();
    assert_eq!(tables[0].pre_comments, vec!["# Table 1 comment"]);
    assert_eq!(tables[1].pre_comments, vec!["# Table 2 comment"]);
}

#[test]
fn multi_table_round_trip_preserves_both_table_comments() {
    let src = "\
# First table header
name:string | age:int
Alice | 30
#! TABLE second
# Second table header
name:string | age:int
Bob | 25
";
    let tables = from_str::<Row>(src).unwrap();
    let out = to_string(&tables).unwrap();
    assert!(out.contains("# First table header\n"), "got: {:?}", out);
    assert!(out.contains("# Second table header\n"), "got: {:?}", out);
}
