// codechi:test zut
use super::*;
use crate::RecordTime::At;

#[test]
fn a_code_ranks_by_what_forget_did_not_clear() {
    for (case, rows, expected) in [
        ("no readable results", vec![], Some(At(9))),
        ("newest stands", vec![(1, true, false), (2, false, false)], Some(At(9))),
        ("newest cleared", vec![(1, false, false), (3, false, false), (5, true, false)], Some(At(3))),
        ("tied with a cleared one", vec![(5, false, false), (5, true, false)], Some(At(9))),
        ("all cleared", vec![(5, true, false)], None),
        ("only older versions", vec![(5, false, true)], None),
        ("current version cleared", vec![(1, true, false), (5, false, true)], None),
    ] {
        let codes = [("a".to_string(), At(9))];
        let results: Vec<_> = rows.into_iter().map(|(time, forgotten, older)| (StoredResult {
            id: "r".into(), key: "a".into(), outcome: "pass".into(), forgotten, made: None, time: At(time), unread: None,
        }, older)).collect();
        let mut groups = BTreeMap::new();
        if !results.is_empty() {
            groups.insert(&codes[0].0, results.iter().map(|(r, older)| (r, *older)).collect());
        }
        assert_eq!(code_times(&codes, &groups).get(&codes[0].0).copied(), expected, "{case}");
    }
}
