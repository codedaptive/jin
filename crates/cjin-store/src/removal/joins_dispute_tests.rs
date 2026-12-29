// codechi:test zut
use super::*;

#[test]
fn a_record_joins_when_its_code_outcome_and_flag_can_be_read() {
    for (case, key, outcome, forgotten, unread, expected) in [
        ("readable", "a", "pass", false, None, true),
        ("cleared", "a", "pass", true, None, false),
        ("unreadable versions", "a", "error", false, Some("unreadable versions"), true),
        ("unreadable time", "a", "error", false, Some("unreadable time"), true),
        ("unreadable key", "", "error", false, Some("unreadable key"), false),
        ("unknown outcome", "a", "bogus", false, Some("unknown outcome"), false),
        ("unknown flag", "a", "error", false, Some("unreadable forgotten flag"), false),
    ] {
        let result = StoredResult {
            serial: 1, id: "r".into(), key: key.into(), outcome: outcome.into(), forgotten, made: None,
            time: crate::RecordTime::At(1), unread: unread.map(String::from),
        };
        assert_eq!(joins_dispute(&result), expected, "{case}");
    }
}
