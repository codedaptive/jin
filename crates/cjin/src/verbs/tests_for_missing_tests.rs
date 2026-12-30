// codechi:test zut
use super::tests_for_missing::tests_for_missing;
use cjin_store::{Newest, Observation, RecordTime::At, Registrations, StoredObservation, StoredOutcome};

#[test]
fn the_unread_pairs_come_back_with_the_registration_on_their_newest_own_record() {
    for (case, latest, unread, rows, expected) in [
        ("newest row", "k", "late", vec![("early", 10), ("late", 20)], Some((Some("late"), "unreadable inputs"))),
        ("unread record newer than every row", "k", "late", vec![("early", 10)], Some((Some("late"), "unreadable inputs"))),
        ("no record left", "k", "gone", vec![("gone", 20)], Some((None, "unreadable inputs"))),
        ("another key is newest", "other", "late", vec![("late", 20)], None),
    ] {
        let mut regs = Registrations::default();
        regs.latest_key.insert("t".into(), Newest::Unusable(latest.into()));
        regs.missing.insert("t".into(), [("k".into(), "unreadable inputs".into())].into());
        let rows: Vec<_> = rows.into_iter()
            .map(|(id, time)| Observation { time: At(time), id: id.into(), outcome: "error".into(), reason: None, cjin: None, duration_ms: None }).collect();
        let actual = tests_for_missing(&regs, "t", "k", vec![(unread.into(), "damaged".into())], &rows,
            |id| Ok((id != "gone").then(String::new)),
            |id| Ok((id != "gone").then(|| StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time: At(20), outcome: StoredOutcome::Skip, reason: None,
            })));
        let registration = expected.map(|(id, reason)| (id.map(String::from), reason.to_string()));
        assert_eq!(actual, Ok((vec![(unread.to_string(), "damaged".to_string())], registration)), "{case}");
    }
}
