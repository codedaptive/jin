// codechi:test zut
use super::*;
use cjin_store::{Observations, SavedRun};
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
                test: "t", key: "k", rows: &[], duration_ms: 0, platform: "",
                outcome: "pass", output: "", caller: "", group: None,
            }]).unwrap();
        }
        assert_eq!(memory.lose(damage), Ok(expected));
        let lost = memory.0.lock().unwrap().lost.clone();
        assert_eq!(lost, if expected { BTreeSet::from([("t".into(), "k".into())]) } else { BTreeSet::new() });
    }

    let memory = Memory::default();
    memory.save_runs(&[SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: 0, platform: "",
        outcome: "pass", output: "", caller: "", group: None,
    }]).unwrap();
    assert_eq!(memory.lose(Damage::SetGone { test: "t".into(), key: "k".into() }), Ok(true));
    memory.save_runs(&[SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: 0, platform: "",
        outcome: "pass", output: "", caller: "", group: None,
    }]).unwrap();
    assert_eq!(memory.0.lock().unwrap().lost, BTreeSet::new());
}
