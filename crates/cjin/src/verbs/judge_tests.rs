// codechi:test zut
use super::judge::judge;
use cjin_store::{MissingHistory, Observation, Observed, RecordTime::At, Registrations, StoredObservation, StoredOutcome, Unusable};
use std::collections::HashMap;

#[test]
fn missing_keys_name_the_registration_reason_only_without_a_live_record_then_records_once() {
    let older = Observation { time: At(10), id: "old".into(), outcome: "error".into(), cjin: None };
    let damaged = ("new".to_string(), "unknown outcome".to_string());
    for (mut unread, readable, lost, gone, expected) in [
        (vec![("old".into(), "unreadable inputs".into())], vec![], true, false, "unknown outcome; unreadable inputs"),
        (vec![], vec![], true, false, "unknown outcome"),
        (vec![], vec![], true, true, "unreadable inputs"),
        (vec![], vec![older], false, false, "unknown outcome; bad output"),
    ] {
        unread.push(damaged.clone());
        let mut regs = Registrations::default();
        if lost {
            regs.missing.insert("t".into(), [("a".into(), "unreadable inputs".into())].into());
            regs.unreadable_inputs.insert("t".into(), ["a".into()].into());
        }
        let rows = HashMap::from([
            (("t".into(), "a".into()), Observed::Missing(MissingHistory { unread, readable })),
            (("t".into(), "b".into()), Observed::Missing(MissingHistory { unread: vec![damaged.clone()], readable: vec![] })),
        ]);
        let result = judge("t", &regs, &rows, Default::default(), |_| Err("bad output".into()), |id| {
            Ok((!gone).then(|| StoredObservation {
                id: id.into(), test: "t".into(), key: "a".into(), time: At(if id == "old" { 10 } else { 20 }),
                outcome: StoredOutcome::Damaged("broken".into()),
            }))
        }).unwrap();
        assert_eq!(result.unreadable, [("a".into(), expected.into())].into(), "{expected}");
    }
}

#[test]
fn a_store_fault_stops_judgment() {
    let history = MissingHistory {
        unread: vec![("bad".into(), "unknown outcome".into())],
        readable: vec![Observation { time: At(1), id: "old".into(), outcome: "error".into(), cjin: None }],
    };
    let rows = HashMap::from([(("t".into(), "a".into()), Observed::Missing(history))]);
    for output in [true, false] {
        let error = Unusable::new("fault").to_string();
        let result = judge("t", &Registrations::default(), &rows, Default::default(),
            |_| if output { Err(error.clone()) } else { Ok(None) },
            |_| if output { Ok(None) } else { Err(error.clone()) });
        assert_eq!(result.err(), Some("store unusable for this call: fault".into()));
    }
}
