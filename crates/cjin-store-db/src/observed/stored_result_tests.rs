// codechi:test zut
use super::*;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Null, Text}};
use cjin_store::{RecordTime, UNREADABLE_FORGOTTEN, UNREADABLE_KEY};

#[test]
fn stored_result_cases() {
    let output = StorageRow::from_pairs([("text", Text("log".into()))]);
    let log = Some(&output);
    let fields = ["id", "key", "pass"];
    for (case, (column, value), output, expected_forgotten, expected_unread, expected_fields) in [
        ("forgotten", ("forgotten", Int(1)), None, true, None, fields),
        ("unreadable forgotten", ("forgotten", Text("x".into())), log, false, Some(UNREADABLE_FORGOTTEN), fields),
        ("unreadable id", ("id", Null), log, false, Some("unreadable id"), ["", "key", "pass"]),
        ("unreadable key", ("key", Int(3)), log, false, Some(UNREADABLE_KEY), ["id", "", "pass"]),
        ("unreadable outcome", ("outcome", Blob(vec![0])), log, false, Some("unreadable outcome"), ["id", "key", ""]),
        ("missing output", ("serial", Int(5)), None, false, Some("its output cannot be read"), fields),
        ("readable", ("serial", Int(5)), log, false, None, fields),
        ("caller supplies serial", ("serial", Null), log, false, None, fields),
    ] {
        let mut row = StorageRow::from_pairs([
            ("id", Text("id".into())), ("key", Text("key".into())), ("outcome", Text("pass".into())),
            ("time", Int(7)), ("forgotten", Int(0)),
        ]);
        row.values.insert(column.into(), value);
        let made = Some((("runner".to_string(), "root".to_string()), 42));
        let result = stored_result(&row, 5, None, output, made.clone());
        assert_eq!(result.forgotten, expected_forgotten, "{case}");
        assert_eq!(result.unread.as_deref(), expected_unread, "{case}");
        assert_eq!(result.serial, 5, "{case}");
        assert_eq!([result.id.as_str(), result.key.as_str(), result.outcome.as_str()], expected_fields, "{case}");
        assert_eq!(result.time, RecordTime::At(7), "{case}");
        assert_eq!(result.made, made, "{case}");
    }
}
