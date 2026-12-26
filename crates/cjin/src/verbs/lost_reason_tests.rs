// codechi:test zut
use super::lost_reason::lost_reason;
use cjin_store::{RecordTime, Registrations, StoredObservation, StoredOutcome};

#[test]
fn a_keys_own_lost_inputs_supply_a_registration_reason_only_without_a_live_unread_record() {
    let mut regs = Registrations::default();
    regs.unreadable_inputs.insert("t".into(), ["lost".into(), "keyless".into()].into());
    regs.missing.insert("t".into(), [
        ("lost".into(), "unreadable inputs".into()),
        ("cut".into(), "unreadable inputs".into()),
        ("keyless".into(), "unreadable key".into()),
    ].into());
    for (case, key, own, expected) in [
        ("no own records", "lost", vec![], Some("unreadable inputs")),
        ("own record gone", "lost", vec!["gone"], Some("unreadable inputs")),
        ("own record live", "lost", vec!["live"], None),
        ("live beside gone", "lost", vec!["gone", "live"], None),
        ("cut off by another key", "cut", vec![], None),
        ("unreadable key", "keyless", vec![], None),
    ] {
        let own: Vec<_> = own.into_iter().map(|id| (id.to_string(), "damaged output".to_string())).collect();
        let reason = lost_reason(&regs, "t", key, &own, |id| Ok((id == "live").then(|| StoredObservation {
            id: id.into(), test: "t".into(), key: key.into(), time: RecordTime::At(10), outcome: StoredOutcome::Skip,
        })));
        assert_eq!(reason, Ok(expected), "{case}");
    }
}
