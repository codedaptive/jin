// codechi:test zut
use super::TypedRow;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Bitmap, Blob, Bool, Int, Null, Text, Timestamp}};

#[test]
fn int_in_accepts_only_an_integer() {
    for (value, expected) in [
        (Some(Int(7)), Ok(7)),
        (Some(Text("7".into())), Err("its process id cannot be read")),
        (None, Err("it has no process id")),
        (Some(Null), Err("it has no process id")),
        (Some(Blob(vec![7])), Err("its process id cannot be read")),
        (Some(Timestamp(7)), Err("its process id cannot be read")),
        (Some(Bitmap(7)), Err("its process id cannot be read")),
        (Some(Bool(true)), Err("its process id cannot be read")),
    ] {
        let row = StorageRow::from_pairs(value.map(|v| ("pid", v)));
        assert_eq!(row.int_in("pid", "process id"), expected.map_err(str::to_owned), "{row:?}");
    }
}

#[test]
fn text_in_accepts_only_text() {
    for (value, expected) in [
        (Some(Text("abc".into())), Ok("abc")),
        (Some(Int(7)), Err("its commit cannot be read")),
        (None, Err("it has no commit")),
        (Some(Null), Err("it has no commit")),
        (Some(Blob(vec![7])), Err("its commit cannot be read")),
    ] {
        let row = StorageRow::from_pairs(value.map(|v| ("head", v)));
        assert_eq!(row.text_in("head", "commit"), expected.map_err(str::to_owned), "{row:?}");
    }
}
