// codechi:test zut
use super::record_reasons;
use cjin_store::{RecordTime, StoredObservation, StoredOutcome, Unusable};

#[test]
fn each_record_is_one_group_newest_first_with_its_reasons_ascending() {
    let unusable = Unusable::new("x").to_string();
    for (case, unread, times, expected) in [
        ("empty", vec![], vec![], Ok(vec![])),
        ("two reasons ascending", vec![("r", "A"), ("r", "B")], vec![("r", 1)], Ok(vec![vec!["A", "B"]])),
        ("two reasons descending", vec![("r", "B"), ("r", "A")], vec![("r", 1)], Ok(vec![vec!["A", "B"]])),
        ("across keys", vec![("a1", "X"), ("b3", "X"), ("b5", "Y")], vec![("a1", 1), ("b3", 3), ("b5", 5)],
            Ok(vec![vec!["Y"], vec!["X"], vec!["X"]])),
        ("two keys' reasons for one record", vec![("r", "Z"), ("s", "Y"), ("r", "X")], vec![("r", 2), ("s", 1)],
            Ok(vec![vec!["X", "Z"], vec!["Y"]])),
        ("unreadable time is newest", vec![("old", "A"), ("lost", "B")], vec![("old", 1)], Ok(vec![vec!["B"], vec!["A"]])),
        ("a gone record is not named", vec![("old", "A"), ("gone", "B")], vec![("old", 1)], Ok(vec![vec!["A"]])),
        ("equal times by id", vec![("z", "A"), ("y", "B")], vec![("z", 4), ("y", 4)], Ok(vec![vec!["B"], vec!["A"]])),
        ("same reason twice", vec![("r", "X"), ("r", "X")], vec![("r", 1)], Ok(vec![vec!["X"]])),
        ("unusable store", vec![("old", "A"), ("unusable", "B")], vec![("old", 1)], Err(unusable.clone())),
    ] {
        let unread: Vec<(String, String)> = unread.into_iter().map(|(id, reason)| (id.into(), reason.into())).collect();
        let groups = record_reasons(&unread, |id| {
            if id == "unusable" {
                return Err(unusable.clone());
            }
            if id == "lost" {
                return Err("bad date".into());
            }
            Ok(times.iter().find(|(name, _)| *name == id).map(|(_, time)| StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time: RecordTime::At(*time),
                outcome: StoredOutcome::Damaged("bad".into()), reason: None,
            }))
        });
        let expected = expected.map(|groups: Vec<Vec<&str>>| groups.into_iter()
            .map(|reasons| reasons.into_iter().map(String::from).collect::<Vec<_>>()).collect::<Vec<_>>());
        assert_eq!(groups, expected, "{case}");
    }
}
