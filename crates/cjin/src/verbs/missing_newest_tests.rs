// codechi:test zut
use super::missing_newest::missing_newest;
use cjin_store::{MissingHistory, Newest, RecordTime, Registrations, StoredObservation, StoredOutcome};

#[test]
fn a_shared_record_is_named_only_on_the_first_key_beside_its_own_reasons() {
    let mut named = Default::default();
    for (key, expected) in [
        ("a", "unreadable key; unknown outcome; unreadable inputs"),
        ("b", "unknown outcome"),
    ] {
        let history = MissingHistory {
            unread: vec![(key.into(), "unknown outcome".into()), ("shared".into(), "unreadable key".into())],
            readable: vec![],
        };
        let record = |id: &str| Ok(Some(StoredObservation {
            id: id.into(), test: "t".into(), key: key.into(), outcome: StoredOutcome::Damaged("broken".into()),
            time: RecordTime::At(if id == "shared" { 20 } else { 10 }),
        }));
        let reasons = missing_newest("t", key, &history, &mut named, |_| Ok(None), record, || {
            let mut regs = Registrations::default();
            regs.latest_key.insert("t".into(), Newest::Unusable("a".into()));
            regs.missing.insert("t".into(), [("a".into(), "unreadable inputs".into())].into());
            Ok(regs)
        });
        assert_eq!(reasons.as_deref(), Ok(expected), "{key}");
    }
}
