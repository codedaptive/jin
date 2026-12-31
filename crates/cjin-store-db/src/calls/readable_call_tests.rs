// codechi:test zut
use super::readable_call;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{self, Blob, Int, Null, Text}};
use cjin_store::OpenCall;

fn check(field: &str, value: Option<TypedValue>, expected: Result<OpenCall, &str>, extra: Vec<(&str, Option<TypedValue>)>) {
    let mut row = StorageRow { values: [
        ("id".into(), Int(1)), ("pid".into(), Int(7)), ("started_ms".into(), Int(70)),
        ("folder".into(), Text("/work/r".into())), ("kind".into(), Text("prove".into())),
        ("last_write".into(), Text("2026-01-01T00:00:00Z".into())),
    ].into() };
    for (field, value) in std::iter::once((field, value)).chain(extra) {
        if let Some(value) = value { row.values.insert(field.into(), value); }
        else { row.values.remove(field); }
    }
    assert_eq!(readable_call(&row), expected.map_err(str::to_owned));
}

macro_rules! readable_call_rows {
    ($(($case:ident, $field:literal, $value:expr, $expected:expr $(, ($extra_field:literal, $extra_value:expr))?)),+ $(,)?) => {$(
        #[test]
        fn $case() { check($field, $value, $expected, vec![$(($extra_field, $extra_value))?]); }
    )+};
}

readable_call_rows!(
    (valid_absent_head, "head", None, Ok(OpenCall { id: 1, pid: 7, started_ms: 70 })),
    (valid_null_head, "head", Some(Null), Ok(OpenCall { id: 1, pid: 7, started_ms: 70 })),
    (valid_text_head, "head", Some(Text("abc".into())), Ok(OpenCall { id: 1, pid: 7, started_ms: 70 })),
    (id_blob, "id", Some(Blob(vec![255])), Err("its id cannot be read")),
    (id_text, "id", Some(Text("1".into())), Err("its id cannot be read")),
    (id_missing, "id", None, Err("it has no id")),
    (pid_blob, "pid", Some(Blob(vec![255])), Err("its process id cannot be read")),
    (pid_text, "pid", Some(Text("7".into())), Err("its process id cannot be read")),
    (pid_missing, "pid", None, Err("it has no process id")),
    (pid_negative, "pid", Some(Int(-1)), Err("its process id cannot be read")),
    (pid_above_u32, "pid", Some(Int(4_294_967_296)), Err("its process id cannot be read")),
    (started_blob, "started_ms", Some(Blob(vec![255])), Err("its start time cannot be read")),
    (started_text, "started_ms", Some(Text("70".into())), Err("its start time cannot be read")),
    (started_missing, "started_ms", None, Err("it has no start time")),
    (folder_blob, "folder", Some(Blob(vec![255])), Err("its folder cannot be read")),
    (folder_integer, "folder", Some(Int(1)), Err("its folder cannot be read")),
    (folder_missing, "folder", None, Err("it has no folder")),
    (folder_null, "folder", Some(Null), Err("it has no folder")),
    (kind_blob, "kind", Some(Blob(vec![255])), Err("its kind cannot be read")),
    (kind_integer, "kind", Some(Int(1)), Err("its kind cannot be read")),
    (kind_missing, "kind", None, Err("it has no kind")),
    (kind_null, "kind", Some(Null), Err("it has no kind")),
    (last_write_blob, "last_write", Some(Blob(vec![255])), Err("its last write time cannot be read")),
    (last_write_integer, "last_write", Some(Int(1)), Err("its last write time cannot be read")),
    (last_write_missing, "last_write", None, Err("it has no last write time")),
    (last_write_null, "last_write", Some(Null), Err("it has no last write time")),
    (head_blob, "head", Some(Blob(vec![255])), Err("its commit cannot be read")),
    (head_integer, "head", Some(Int(1)), Err("its commit cannot be read")),
    (started_and_folder_blob, "started_ms", Some(Blob(vec![255])), Err("its start time cannot be read; its folder cannot be read"), ("folder", Some(Blob(vec![255])))),
    (folder_null_and_last_write_integer, "folder", Some(Null), Err("it has no folder; its last write time cannot be read"), ("last_write", Some(Int(1)))),
);
