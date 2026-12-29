// codechi:test zut
use super::row_match;
use ccsrv_db::persistence_kit::{Column, StoragePredicate::{And, Eq, IsNull}, StorageRow, TypedValue::{Int, Null, Text}};

#[test]
fn matches_every_cell_and_a_null_by_is_null() {
    let row = StorageRow::from_pairs([("a", Int(3)), ("b", Null), ("c", Text("x".into()))]);
    let expected = And(vec![
        Eq(Column::new("t", "a"), Int(3)),
        IsNull(Column::new("t", "b")),
        Eq(Column::new("t", "c"), Text("x".into())),
    ]);
    assert_eq!(format!("{:?}", row_match("t", &row)), format!("{expected:?}"));
}
