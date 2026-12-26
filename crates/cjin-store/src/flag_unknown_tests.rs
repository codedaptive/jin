// codechi:test zut
use super::*;

#[test]
fn only_an_unreadable_forgotten_flag_is_unknown() {
    for (unread, forgotten, expected) in [
        (Some("unreadable forgotten flag"), false, true),
        (Some("unreadable key"), false, false),
        (None, false, false),
        (None, true, false),
    ] {
        let result = StoredResult {
            serial: 1, id: "r".into(), key: "a".into(), outcome: "pass".into(), forgotten, made: None,
            time: crate::RecordTime::At(1), unread: unread.map(String::from),
        };
        assert_eq!(flag_unknown(&result), expected, "{unread:?} {forgotten}");
    }
}
