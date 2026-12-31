// codechi:test zut
use super::lost_reason::lost_reason;
use cjin_store::{Newest, Observation, RecordTime::At, Registrations, StoredObservation, StoredOutcome};

#[test]
fn the_newest_keys_registration_reason_goes_with_its_newest_own_record() {
    for (case, latest, reason, own, readable, expected) in [
        ("newest is readable", "k", "unreadable inputs", vec!["live"], vec![("row", 40)], Some((Some("row"), "unreadable inputs"))),
        ("newest is unread", "k", "unreadable inputs", vec!["old", "live"], vec![("row", 20)], Some((Some("live"), "unreadable inputs"))),
        ("equal times choose the lowest id", "k", "unreadable inputs", vec!["live"], vec![("row", 30)], Some((Some("live"), "unreadable inputs"))),
        ("newest is gone", "k", "unreadable inputs", vec!["old", "gone"], vec![], Some((Some("old"), "unreadable inputs"))),
        ("no record left", "k", "unreadable inputs", vec!["gone"], vec![], Some((None, "unreadable inputs"))),
        ("another key is newest", "other", "unreadable inputs", vec!["live"], vec![], None),
        ("unreadable time", "k", "unreadable time", vec!["live"], vec![], Some((Some("live"), "unreadable time"))),
        ("unreadable key", "k", "unreadable key", vec!["live"], vec![], None),
        ("keyless record is not its own", "k", "unreadable inputs", vec!["old", "keyless"], vec![], Some((Some("old"), "unreadable inputs"))),
        ("readable row is gone", "k", "unreadable inputs", vec!["old"], vec![("cleared", 40)], Some((Some("old"), "unreadable inputs"))),
    ] {
        let mut regs = Registrations::default();
        regs.latest_key.insert("t".into(), Newest::Unusable(latest.into()));
        regs.missing.insert("t".into(), [("k".into(), reason.into())].into());
        let own: Vec<(String, String)> = own.into_iter()
            .map(|id| (id.into(), if id == "keyless" { "unreadable key" } else { "unknown outcome" }.into())).collect();
        let readable: Vec<_> = readable.into_iter()
            .map(|(id, time)| Observation { time: At(time), id: id.into(), outcome: "error".into(), reason: None, cjin: None, duration_ms: None }).collect();
        let actual = lost_reason(&regs, "t", "k", &own, &readable,
            |id| Ok((id != "cleared").then(String::new)),
            |id| Ok([("old", 10), ("live", 30), ("keyless", 50)].into_iter().find(|(name, _)| *name == id).map(|(_, time)| StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time: At(time), outcome: StoredOutcome::Skip, reason: None,
            })));
        assert_eq!(actual, Ok(expected.map(|(id, reason)| (id.map(String::from), reason.to_owned()))), "{case}");
    }
}
