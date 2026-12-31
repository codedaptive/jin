// codechi:test zut
use super::judge::judge;
use cjin_store::{DamagedRecord, Newest, Observation, RecordTime::At, Recorded, Registrations, StoredObservation, StoredOutcome, Unusable};
use std::collections::HashMap;

fn damaged(id: &str, time: i64, reason: &str) -> Recorded {
    Recorded::Damaged(DamagedRecord { time: At(time), id: id.into(), reason: reason.into() })
}

fn read(id: &str, time: i64) -> Recorded {
    Recorded::Read(Observation { time: At(time), id: id.into(), outcome: "error".into(), cjin: None, reason: None, duration_ms: None })
}

#[test]
fn the_latest_unusable_keys_reason_joins_its_newest_own_record_or_stands_alone() {
    let newest = damaged("new", 20, "unknown outcome");
    for (mut records, lost, gone, expected, ids) in [
        (vec![damaged("old", 10, "unreadable inputs")], true, false, "unknown outcome; unreadable inputs; unreadable inputs", vec!["new", "old"]),
        (vec![], true, false, "unknown outcome; unreadable inputs", vec!["new"]),
        (vec![], true, true, "unreadable inputs", vec![]),
        (vec![read("old", 10)], true, false, "unknown outcome; unreadable inputs; bad output", vec!["new", "old"]),
        (vec![read("old", 10)], false, false, "unknown outcome; bad output", vec!["new", "old"]),
    ] {
        records.push(newest.clone());
        let mut regs = Registrations::default();
        if lost {
            regs.missing.insert("t".into(), [("a".into(), "unreadable inputs".into())].into());
            regs.latest_key.insert("t".into(), Newest::Unusable("a".into()));
        }
        let rows = HashMap::from([
            (("t".into(), "a".into()), records),
            (("t".into(), "b".into()), vec![newest.clone()]),
        ]);
        let result = judge("t", &regs, &rows, Default::default(), |_| Err("bad output".into()), |id| {
            Ok((!gone).then(|| StoredObservation {
                id: id.into(), test: "t".into(), key: "a".into(), time: At(if id == "old" { 10 } else { 20 }),
                outcome: StoredOutcome::Damaged("broken".into()), reason: None,
            }))
        }).unwrap();
        assert_eq!(result.reasons, expected);
        assert_eq!(result.ids, ids, "{expected}");
    }
}

#[test]
fn a_registration_reason_joins_a_shared_record_under_the_first_key() {
    let mut regs = Registrations::default();
    regs.missing.insert("t".into(), [("b".into(), "unreadable inputs".into())].into());
    regs.latest_key.insert("t".into(), Newest::Unusable("b".into()));
    let shared = damaged("shared", 20, "unknown outcome");
    let rows = HashMap::from([
        (("t".into(), "a".into()), vec![shared.clone()]),
        (("t".into(), "b".into()), vec![shared]),
    ]);
    let result = judge("t", &regs, &rows, Default::default(), |_| Ok(Some("output".into())), |id| {
        Ok(Some(StoredObservation {
            id: id.into(), test: "t".into(), key: "b".into(), time: At(20),
            outcome: StoredOutcome::Damaged("unknown outcome".into()), reason: None,
        }))
    }).unwrap();
    assert_eq!(result.reasons, "unknown outcome; unreadable inputs");
    assert_eq!(result.ids, ["shared"]);
}

#[test]
fn older_damage_is_named_while_a_newer_result_is_kept() {
    let rows = HashMap::from([(("t".into(), "a".into()), vec![damaged("old", 10, "unknown outcome"), read("new", 20)])]);
    let result = judge("t", &Registrations::default(), &rows, ["a".into()].into(),
        |_| Ok(Some("output".into())), |id| Ok(Some(StoredObservation {
            id: id.into(), test: "t".into(), key: "a".into(), time: At(10),
            outcome: StoredOutcome::Damaged("unknown outcome".into()), reason: None,
        }))).unwrap();
    let [row] = result.pooled.as_slice() else { panic!("{:?}", result.pooled) };
    assert_eq!(row.id, "new");
    assert_eq!(row.time, At(20));
    assert_eq!(row.outcome, "error");
    assert_eq!(result.held, ["a"]);
    assert_eq!(result.reasons, "unknown outcome");
    assert_eq!(result.ids, ["old"]);
}

#[test]
fn reasons_follow_key_order_with_keyless_last_and_only_named_ids() {
    let mut regs = Registrations::default();
    regs.unread.insert("t".into(), vec![("keyless".into(), "missing key".into()), ("gone".into(), "gone".into())]);
    let rows = HashMap::from([
        (("t".into(), "b".into()), vec![damaged("second", 30, "broken"), damaged("first", 10, "broken")]),
        (("t".into(), "a".into()), vec![damaged("first", 10, "broken"), damaged("other", 20, "bad output")]),
    ]);
    let lookups = std::cell::Cell::new(0);
    let result = judge("t", &regs, &rows, Default::default(), |_| Ok(None), |id| {
        lookups.set(lookups.get() + 1);
        let (key, time) = match id {
            "gone" => return Ok(None),
            "keyless" => return Err("bad time".into()),
            "first" => ("a", 10), "other" => ("a", 20), "second" => ("b", 30), _ => panic!("{id}"),
        };
        Ok(Some(StoredObservation {
            id: id.into(), test: "t".into(), key: key.into(), time: At(time),
            outcome: StoredOutcome::Damaged("broken".into()), reason: None,
        }))
    }).unwrap();
    assert_eq!(result.reasons, "bad output; broken; broken; missing key");
    assert_eq!(result.ids, ["first", "keyless", "other", "second"]);
    assert_eq!(lookups.get(), 6);
}

#[test]
fn pooled_holds_only_holding_keys_whose_own_answer_is_not_missing() {
    let skip = Recorded::Read(Observation {
        time: At(20), id: "skip".into(), outcome: "skipped".into(), cjin: None, reason: None, duration_ms: None,
    });
    let mut failures = Vec::new();
    for (case, history, holding, output, expected) in [
        ("missing", vec![read("bad", 20)], true, Err("not text"), vec![]),
        ("skipped with damage", vec![damaged("old", 10, "broken"), skip.clone()], true, Ok(Some("output")), vec![]),
        ("skipped without damage", vec![skip], true, Ok(Some("output")), vec!["skip"]),
        ("empty kept with damage", vec![damaged("old", 10, "broken"), read("gone", 20)], true, Ok(None), vec![]),
        ("empty kept without damage", vec![read("gone", 20)], true, Ok(None), vec!["gone"]),
        ("kept", vec![read("kept", 20)], true, Ok(Some("output")), vec!["kept"]),
        ("not holding", vec![read("kept", 20)], false, Ok(Some("output")), vec![]),
    ] {
        let rows = HashMap::from([(("t".into(), "k".into()), history)]);
        let held = if holding { ["k".into()].into() } else { Default::default() };
        let result = judge("t", &Registrations::default(), &rows, held,
            |_| output.map(|text| text.map(str::to_owned)).map_err(str::to_owned), |_| Ok(None));
        match result {
            Ok(judged) => {
                let ids: Vec<_> = judged.pooled.iter().map(|row| row.id.as_str()).collect();
                if ids != expected { failures.push(format!("{case}: expected {expected:?}, got {ids:?}")); }
            }
            Err(error) => failures.push(format!("{case}: {error}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_store_fault_stops_judgment() {
    let records = vec![read("old", 1), damaged("bad", 2, "unknown outcome")];
    let rows = HashMap::from([(("t".into(), "a".into()), records)]);
    for output in [true, false] {
        let error = Unusable::new("fault").to_string();
        let result = judge("t", &Registrations::default(), &rows, Default::default(),
            |_| if output { Err(error.clone()) } else { Ok(None) },
            |_| if output { Ok(None) } else { Err(error.clone()) });
        assert_eq!(result.err(), Some("store unusable for this call: fault".into()));
    }
}
