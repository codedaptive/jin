// codechi:test zut
use super::*;
use crate::RecordTime::At;

#[test]
fn a_code_ranks_by_what_forget_did_not_clear() {
    for (case, rows, unknown, expected) in [
        ("no readable results", vec![], None, Some(At(9))),
        ("newest stands", vec![(1, true, false), (2, false, false)], None, Some(At(9))),
        ("newest cleared", vec![(1, false, false), (3, false, false), (5, true, false)], None, Some(At(3))),
        ("tied with a cleared one", vec![(5, false, false), (5, true, false)], None, Some(At(9))),
        ("all cleared", vec![(5, true, false)], None, None),
        ("only older versions", vec![(5, false, true)], None, None),
        ("current version cleared", vec![(1, true, false), (5, false, true)], None, None),
        ("newest has an unknown flag", vec![(1, false, false), (3, false, false)], Some(At(5)), Some(At(3))),
        ("unknown flag older than the newest", vec![(5, false, false)], Some(At(3)), Some(At(9))),
        ("unknown flag tied with the standing result", vec![(5, false, false)], Some(At(5)), Some(At(9))),
        ("unknown flag whose time cannot be read", vec![(5, false, false)], Some(crate::RecordTime::Unreadable), Some(At(5))),
        ("only an unknown flag", vec![], Some(At(5)), None),
    ] {
        let codes = [("a".to_string(), At(9))];
        let results: Vec<_> = rows.into_iter().zip(1..).map(|((time, forgotten, older), serial)| (StoredResult {
            serial, id: "r".into(), key: "a".into(), outcome: "pass".into(), forgotten, made: None, time: At(time), unread: None,
        }, older)).collect();
        let mut groups = BTreeMap::new();
        if !results.is_empty() {
            groups.insert(&codes[0].0, results.iter().map(|(r, older)| (r, *older)).collect());
        }
        let unknown: Vec<_> = unknown.into_iter().map(|time| StoredResult {
            serial: 100, id: "u".into(), key: "a".into(), outcome: "pass".into(), forgotten: false, made: None, time,
            unread: Some("unreadable forgotten flag".into()),
        }).collect();
        assert_eq!(code_times(&codes, &groups, &unknown.iter().collect::<Vec<_>>()).get(&codes[0].0).copied(), expected, "{case}");
    }
}
