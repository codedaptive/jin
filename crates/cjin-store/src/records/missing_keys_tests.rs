// codechi:test zut
use super::missing_keys;
use crate::RecordTime::{self, At, Unreadable};

#[test]
fn an_unreadable_record_makes_missing_every_key_not_newer_than_it_with_its_reason() {
    let at = |key: &str, time: RecordTime, reason: Option<&str>| (key.to_string(), Some(time), reason.map(String::from));
    let bare = |key: &str, reason: Option<&str>| (key.to_string(), None, reason.map(String::from));
    for (case, records, expected) in [
        ("nothing unreadable", vec![at("a", At(1), None), at("b", At(2), None)], vec![]),
        ("older key goes, newer answers", vec![at("a", At(1), None), at("b", At(2), Some("r-b")), at("c", At(3), None)], vec![("a", "r-b"), ("b", "r-b")]),
        ("equal time is not newer", vec![at("a", At(2), None), at("b", At(2), Some("r-b"))], vec![("a", "r-b"), ("b", "r-b")]),
        ("a key's newest record decides", vec![at("a", At(1), None), at("a", At(3), None), at("b", At(2), Some("r-b"))], vec![("b", "r-b")]),
        ("unreadable time counts as newest", vec![at("a", At(5), None), at("b", Unreadable, Some("r-b"))], vec![("a", "r-b"), ("b", "r-b")]),
        ("a key with no timed record", vec![bare("a", None), at("b", At(2), Some("r-b"))], vec![("a", "r-b"), ("b", "r-b")]),
        ("an unreadable key with no time is missing alone", vec![at("a", At(1), None), bare("b", Some("r-b"))], vec![("b", "r-b")]),
        ("own reason over the newer maker's", vec![at("a", At(1), Some("r-a")), at("b", At(2), Some("r-b")), at("c", At(1), None)], vec![("a", "r-a"), ("b", "r-b"), ("c", "r-b")]),
        ("a tie gives the least key's reason", vec![at("x", At(1), None), at("b", At(2), Some("r-b")), at("a", At(2), Some("r-a"))], vec![("a", "r-a"), ("b", "r-b"), ("x", "r-a")]),
        ("a key's timed own record over its untimed one", vec![bare("a", Some("r-inputs")), at("a", Unreadable, Some("r-time")), at("b", At(1), None)], vec![("a", "r-time"), ("b", "r-time")]),
    ] {
        let expected: Vec<(String, String)> = expected.into_iter().map(|(k, r): (&str, &str)| (k.into(), r.into())).collect();
        assert_eq!(missing_keys(records).into_iter().collect::<Vec<_>>(), expected, "{case}");
    }
}
