// codechi:test zut
use super::readable_call;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{self, Blob, Int, Null, Text}};
use cjin_store::OpenCall;

fn check(field: &str, value: Option<TypedValue>, valid: bool) {
    let mut row = StorageRow { values: [
        ("id".into(), Int(1)), ("pid".into(), Int(7)), ("started_ms".into(), Int(70)),
        ("folder".into(), Text("/work/r".into())), ("kind".into(), Text("prove".into())),
        ("last_write".into(), Text("2026-01-01T00:00:00Z".into())),
    ].into() };
    if let Some(value) = value { row.values.insert(field.into(), value); }
    else { row.values.remove(field); }
    let expected = valid.then_some(OpenCall { id: 1, pid: 7, started_ms: 70 });
    assert_eq!(readable_call(&row), expected);
}

macro_rules! readable_call_rows {
    ($(($case:ident, $field:literal, $value:expr, $valid:expr)),+ $(,)?) => {$(
        #[test]
        fn $case() { check($field, $value, $valid); }
    )+};
}

readable_call_rows!(
    (valid_absent_head, "head", None, true),
    (valid_null_head, "head", Some(Null), true),
    (valid_text_head, "head", Some(Text("abc".into())), true),
    (id_blob, "id", Some(Blob(vec![255])), false),
    (id_text, "id", Some(Text("1".into())), false),
    (id_missing, "id", None, false),
    (pid_blob, "pid", Some(Blob(vec![255])), false),
    (pid_text, "pid", Some(Text("7".into())), false),
    (pid_missing, "pid", None, false),
    (pid_negative, "pid", Some(Int(-1)), false),
    (pid_above_u32, "pid", Some(Int(4_294_967_296)), false),
    (started_blob, "started_ms", Some(Blob(vec![255])), false),
    (started_text, "started_ms", Some(Text("70".into())), false),
    (started_missing, "started_ms", None, false),
    (folder_blob, "folder", Some(Blob(vec![255])), false),
    (folder_integer, "folder", Some(Int(1)), false),
    (folder_missing, "folder", None, false),
    (kind_blob, "kind", Some(Blob(vec![255])), false),
    (kind_integer, "kind", Some(Int(1)), false),
    (kind_missing, "kind", None, false),
    (last_write_blob, "last_write", Some(Blob(vec![255])), false),
    (last_write_integer, "last_write", Some(Int(1)), false),
    (last_write_missing, "last_write", None, false),
    (head_blob, "head", Some(Blob(vec![255])), false),
    (head_integer, "head", Some(Int(1)), false),
);
