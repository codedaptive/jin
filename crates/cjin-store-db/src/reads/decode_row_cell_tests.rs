use super::decode_row_cell::decode_row_cell;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Null, Text}};
use cjin_rows::Row;

#[test]
fn decode_row_cell_preserves_rows_and_distinguishes_damage() {
    let encoded = r#"[["env","MODE","-"],["file","source","hash"]]"#;
    let rows = vec![Row::new("env", "MODE", "-"), Row::new("file", "source", "hash")];
    for (value, expected) in [
        (Some(Text(encoded.into())), Ok(rows.clone())),
        (Some(Blob(encoded.as_bytes().to_vec())), Ok(rows)),
        (Some(Text("not rows".into())), Err("its rows cannot be decoded".into())),
        (Some(Blob(b"not rows".to_vec())), Err("its rows cannot be read".into())),
        (Some(Blob(vec![0xff])), Err("its rows cannot be read".into())),
        (Some(Int(1)), Err("its rows cannot be read".into())),
        (Some(Null), Err("it has no rows".into())),
        (None, Err("it has no rows".into())),
    ] {
        let row = StorageRow::new(value.into_iter().map(|cell| ("reads".into(), cell)).collect());
        assert_eq!(decode_row_cell(&row, "reads"), expected, "{:?}", row.get("reads"));
    }
}
