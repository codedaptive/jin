// codechi:test zut
use super::*;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};
use cjin_store::{RecordTime, UNREADABLE_FORGOTTEN, UNREADABLE_KEY};

#[test]
fn stored_result_cases() {
    let output = StorageRow::from_pairs([("text", Text("log".into()))]);
    for (case, forgotten, key, output, expected_forgotten, expected_unread) in [
        ("forgotten", Int(1), Text("key".into()), None, true, None),
        ("unreadable forgotten", Text("x".into()), Text("key".into()), Some(&output), false, Some(UNREADABLE_FORGOTTEN)),
        ("unreadable key", Int(0), Int(3), Some(&output), false, Some(UNREADABLE_KEY)),
        ("missing output", Int(0), Text("key".into()), None, false, Some("its output cannot be read")),
        ("readable", Int(0), Text("key".into()), Some(&output), false, None),
    ] {
        let row = StorageRow { values: [
            ("serial".into(), Int(5)),
            ("id".into(), Text("id".into())),
            ("key".into(), key),
            ("outcome".into(), Text("pass".into())),
            ("time".into(), Int(7)),
            ("forgotten".into(), forgotten),
        ].into() };
        let made = Some((("runner".to_string(), "root".to_string()), 42));
        let result = stored_result(&row, None, output, made.clone());
        assert_eq!(result.forgotten, expected_forgotten, "{case}");
        assert_eq!(result.unread.as_deref(), expected_unread, "{case}");
        assert_eq!(result.serial, 5, "{case}");
        assert_eq!(result.id, "id", "{case}");
        assert_eq!(result.outcome, "pass", "{case}");
        assert_eq!(result.time, RecordTime::At(7), "{case}");
        assert_eq!(result.made, made, "{case}");
        if case == "readable" {
            assert_eq!(result.key, "key");
        }
    }
}
