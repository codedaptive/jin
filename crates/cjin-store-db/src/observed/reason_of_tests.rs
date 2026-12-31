// codechi:test zut
use super::reason_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text}};
use cjin_rows::Reason;

#[test]
fn stored_reason_types() {
    for (cell, expected) in [
        (Some(Int(3)), Err("its reason is not text".into())),
        (Some(Text("not a word".into())), Err("its reason is not one Jin writes".into())),
        (Some(Text("Exit 3".into())), Err("its reason is not one Jin writes".into())),
        (Some(Text("exit 3".into())), Ok(Some(Reason::Exit(3)))),
        (Some(Text("signal SIGKILL".into())), Ok(Some(Reason::Signal("SIGKILL".into())))),
        (Some(Null), Ok(None)),
        (None, Ok(None)),
    ] {
        let row = StorageRow::from_pairs(cell.into_iter().map(|value| ("reason", value)));
        assert_eq!(reason_of(&row), expected, "{:?}", row.get("reason"));
    }
}
