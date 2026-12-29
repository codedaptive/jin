// codechi:test zut
use super::judged_output;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Text}};

#[test]
fn an_absent_output_row_is_no_output_and_a_damaged_one_is_an_error() {
    for (case, row, expected) in [
        ("absent row", None, Ok(None)),
        ("text", Some(StorageRow::from_pairs([("text", Text("log".into()))])), Ok(Some("log"))),
        ("blob", Some(StorageRow::from_pairs([("text", Blob(vec![0]))])), Err("its output cannot be decoded")),
        ("row without text", Some(StorageRow::from_pairs([("serial", Text("1".into()))])), Err("its output cannot be decoded")),
    ] {
        assert_eq!(judged_output(row.as_ref()), expected.map(|text| text.map(String::from)).map_err(String::from), "{case}");
    }
}
