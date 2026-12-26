// codechi:test zut
use super::missing_newest::missing_newest;
use cjin_store::{MissingHistory, Newest, Observation, RecordTime::At, Registrations, StoredObservation, StoredOutcome};

#[test]
fn every_unread_record_comes_back_with_the_registration_on_the_newest_own_one() {
    let unread = [("old", "unknown outcome"), ("keyless", "unreadable key")];
    for (case, latest, readable, expected, registration) in [
        ("a keyless record is not its own", "k", vec![], vec![unread[0], unread[1]], Some((Some("old"), "unreadable inputs"))),
        ("a readable record with a damaged output", "k", vec!["damaged"],
            vec![unread[0], unread[1], ("damaged", "not text")], Some((Some("damaged"), "unreadable inputs"))),
        ("another key is newest", "other", vec![], vec![unread[0], unread[1]], None),
    ] {
        let owned = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
            pairs.iter().map(|(id, reason)| (id.to_string(), reason.to_string())).collect()
        };
        let mut regs = Registrations::default();
        regs.latest_key.insert("t".into(), Newest::Unusable(latest.into()));
        regs.missing.insert("t".into(), [("k".into(), "unreadable inputs".into())].into());
        let history = MissingHistory {
            unread: owned(&unread),
            readable: readable.into_iter()
                .map(|id: &str| Observation { time: At(20), id: id.into(), outcome: "error".into(), cjin: None }).collect(),
        };
        let actual = missing_newest("t", "k", &history, &regs, |_| Err("not text".into()), |id| Ok(Some(StoredObservation {
            id: id.into(), test: "t".into(), key: "k".into(), outcome: StoredOutcome::Skip,
            time: At(if id == "keyless" { 30 } else { 10 }),
        })));
        let registration = registration.map(|(id, reason): (Option<&str>, &str)| (id.map(String::from), reason.to_string()));
        assert_eq!(actual, Ok((owned(&expected), registration)), "{case}");
    }
}
