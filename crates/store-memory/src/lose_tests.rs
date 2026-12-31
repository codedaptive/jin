// codechi:test zut
use super::*;
use cjin_rows::Reason;
use cjin_store::{Observations, SavedRun, StoredOutcome};
use std::collections::BTreeSet;

#[test]
fn lose_marks_existing_inputs_and_save_restores_them() {
    for (damage, expected) in [
        (Damage::SetGone { test: "t".into(), key: "k".into() }, true),
        (Damage::RowGone { test: "t".into(), key: "k".into() }, true),
        (Damage::SetGone { test: "missing".into(), key: "k".into() }, false),
    ] {
        let memory = Memory::default();
        if expected {
            memory.save_runs(&[SavedRun {
                test: "t", key: "k", rows: &[], duration_ms: Some(0), platform: "",
                outcome: "pass", reason: None, output: "", caller: "", group: None,
            }], &[]).unwrap();
        }
        assert_eq!(memory.lose(damage), Ok(expected));
        let lost = memory.0.lock().unwrap().lost.clone();
        assert_eq!(lost, if expected { BTreeSet::from([("t".into(), "k".into())]) } else { BTreeSet::new() });
    }

    let memory = Memory::default();
    memory.save_runs(&[SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: Some(0), platform: "",
        outcome: "pass", reason: None, output: "", caller: "", group: None,
    }], &[]).unwrap();
    assert_eq!(memory.lose(Damage::SetGone { test: "t".into(), key: "k".into() }), Ok(true));
    memory.save_runs(&[SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: Some(0), platform: "",
        outcome: "pass", reason: None, output: "", caller: "", group: None,
    }], &[]).unwrap();
    assert_eq!(memory.0.lock().unwrap().lost, BTreeSet::new());
}

#[test]
fn lose_marks_an_id_unreadable_only_for_a_saved_record() {
    for held in [false, true] {
        let memory = Memory::default();
        let saved = memory.save_run(&SavedRun {
            test: "t", key: "k", rows: &[], duration_ms: Some(0), platform: "",
            outcome: "pass", reason: None, output: "", caller: "", group: None,
        }, &[]).unwrap();
        let id = if held { saved.as_str() } else { "missing" };
        assert_eq!(memory.lose(Damage::IdUnreadable { id: id.into() }), Ok(held));
        let history = memory.observations_of(&["t".into()]).unwrap();
        let records = &history[&("t".into(), "k".into())];
        if held {
            assert!(matches!(&records[..], [cjin_store::Recorded::Damaged(row)] if row.id.is_empty() && row.reason == "its id cannot be read"));
        } else {
            assert!(matches!(&records[..], [cjin_store::Recorded::Read(row)] if row.id == saved));
        }
    }
}

#[test]
fn lose_marks_only_a_saved_record_unreadable() {
    let memory = Memory::default();
    let saved = memory.save_run(&SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: Some(0), platform: "",
        outcome: "fail", reason: Some(Reason::Exit(3)), output: "", caller: "", group: None,
    }, &[]).unwrap();
    assert_eq!(memory.observation_of(&saved).unwrap().unwrap().reason, Some(Reason::Exit(3)));
    for (id, expected) in [("missing", false), (saved.as_str(), true)] {
        assert_eq!(memory.lose(Damage::Unreadable { id: id.into(), reason: "bad reason".into() }), Ok(expected));
        let state = memory.0.lock().unwrap();
        assert_eq!(state.unreadable.contains_key(id), expected);
        assert!(state.lost.is_empty());
    }
    let found = memory.observation_of(&saved).unwrap().unwrap();
    assert_eq!(found.outcome, StoredOutcome::Damaged("bad reason".into()));
    assert_eq!(found.reason, None);
}
