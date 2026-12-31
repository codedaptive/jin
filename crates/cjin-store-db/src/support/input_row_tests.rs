use super::input_row;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text, Timestamp}};
use cjin_rows::Row;

#[test]
fn input_row_reads_only_whole_rows() {
    let whole = values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)]);
    let mut failures = Vec::new();
    let actual = input_row(&StorageRow::new(whole.clone()));
    if actual != Ok((Row::new("wt", "a.rs", "h"), 3)) {
        failures.push(format!("whole row: got {actual:?}"));
    }
    let text = [None, Some(Null), Some(Int(7))];
    let position = [None, Some(Null), Some(Text("wrong".into())), Some(Timestamp(0)), Some(Int(-1))];
    for (column, cases, missing, wrong) in [
        ("kind", &text[..], "it has no kind", "its kind cannot be read"),
        ("name", &text[..], "it has no name", "its name cannot be read"),
        ("hash", &text[..], "it has no hash", "its hash cannot be read"),
        ("position", &position[..], "it has no position", "its position cannot be read"),
    ] {
        for value in cases {
            let mut row = whole.clone();
            row.remove(column);
            if let Some(value) = value { row.insert(column.into(), value.clone()); }
            let expected = if matches!(value, None | Some(Null)) { missing } else { wrong };
            let actual = input_row(&StorageRow::new(row));
            if actual != Err(expected.into()) {
                failures.push(format!("{column} {value:?}: got {actual:?}, expected {expected}"));
            }
        }
    }
    let damaged = values(&[], &[("name", 1), ("position", -1)]);
    assert_eq!(input_row(&StorageRow::new(damaged)), Err(
        "it has no kind; its name cannot be read; it has no hash; its position cannot be read".into(),
    ));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
