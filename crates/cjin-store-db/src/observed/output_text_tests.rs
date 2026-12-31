// codechi:test zut
use super::output_text;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Null, Text}};

#[test]
fn tells_a_missing_output_from_one_that_is_not_text() {
    for (cell, expected) in [
        (Some(Text("log".into())), Ok("log")),
        (Some(Text(String::new())), Ok("")),
        (Some(Blob(vec![0])), Err("its output cannot be decoded")),
        (Some(Null), Err("its output cannot be decoded")),
        (None, Err("its output cannot be read")),
    ] {
        let row = cell.map(|cell| StorageRow::from_pairs([("text", cell)]));
        assert_eq!(output_text(row.as_ref()), expected.map_err(String::from));
    }
}
