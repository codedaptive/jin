// codechi:test zut
use super::row_key_cells;
use ccsrv_db::persistence_kit::{
    StorageRow,
    TypedValue::{Blob, Int, Null, Text},
};

#[test]
fn key_cells_follow_the_key_order_and_keep_each_stored_value() {
    let row = StorageRow::new(
        [("id", Int(7)), ("unit", Text("lib".into())), ("artifact", Blob(vec![0xff])), ("test", Null)]
            .map(|(column, value)| (column.to_string(), value))
            .into(),
    );
    for (key, cells) in [
        (vec!["unit", "id"], vec![Some(Text("lib".into())), Some(Int(7))]),
        (vec!["artifact", "test", "gone"], vec![Some(Blob(vec![0xff])), Some(Null), None]),
        (vec![], vec![]),
    ] {
        assert_eq!(row_key_cells(&row, &key), cells, "{key:?}");
    }
}
