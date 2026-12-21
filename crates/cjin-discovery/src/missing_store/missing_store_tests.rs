// codechi:test zut
use super::MissingStore;
use cjin_store::{Deadline, History, Inventories, Observations, SavedRun, Unusable};
use std::time::Duration;
use store_memory::Memory;
#[test]
fn plain_write_fault_masks_a_later_inner_budget_stop_until_lifted() {
    let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    let store = MissingStore::new(&memory);
    store.write((), |_| Err("4:disk full".into())).unwrap();
    assert!(!store.read_budget_passed());
    assert!(memory.findings().is_err());
    assert!(!store.read_budget_passed());
    assert!(store.read_window(Duration::ZERO));
    assert!(!store.unusable());
    store.findings().unwrap();
    assert!(store.read_budget_passed());
}

#[test]
fn inventory_needs_features_are_forwarded() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let features = [("kit::seams".to_string(), "a/feat".to_string())].into();
    for (source, map, plain) in [("some", Some(&features), false), ("none", None, false), ("plain", None, true)] {
        let saved = if plain {
            store.save_inventory(source, "k", &[], &[], &[])
        } else {
            store.save_inventory_needing(source, "k", &[], &[], &[], map)
        };
        assert_eq!(saved, Ok(()), "{source}");
        assert_eq!(memory.inventories_of(source).unwrap()[0].needs_features.as_ref(), map, "{source}");
    }
}

#[test]
fn save_runs_replacing_by_store_state() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let run = |outcome| SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: 1, platform: "local",
        outcome, output: "", caller: "", group: None,
    };
    let replaced = [("t".into(), vec!["k".into()])];
    assert_eq!(store.save_run(&run("fail")).unwrap(), "1");
    assert_eq!(store.save_runs_replacing(&[run("pass")], &replaced, &[]).unwrap(), ["2"]);
    let observations = store.observations_of(&["t".into()]).unwrap();
    let active = &observations[&("t".into(), "k".into())];
    assert_eq!(active.iter().map(|obs| obs.id.as_str()).collect::<Vec<_>>(), ["2"]);

    store.read::<()>(|_| Err(format!("lookup: {}", Unusable::new("deadline"))));
    assert_eq!(store.save_runs_replacing(&[run("pass")], &replaced, &[]).unwrap(), [""]);
}

#[test]
fn forget_passes_by_store_state() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let run = |outcome| SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: 1, platform: "local",
        outcome, output: "", caller: "", group: None,
    };
    let targets = [("t".into(), vec!["k".into()])];
    let ids = || {
        let observations = memory.observations_of(&["t".into()]).unwrap();
        observations[&("t".into(), "k".into())].iter().map(|obs| obs.id.clone()).collect::<Vec<_>>()
    };
    assert_eq!(store.save_runs(&[run("pass"), run("fail")]).unwrap(), ["1", "2"]);
    assert_eq!(store.forget_passes(&targets), Ok(1));
    assert_eq!(ids(), ["2"]);

    assert_eq!(store.save_run(&run("pass")).unwrap(), "3");
    store.read::<()>(|_| Err(format!("lookup: {}", Unusable::new("deadline"))));
    assert_eq!(store.forget_passes(&targets), Err(Unusable::new("deadline").to_string()));
    assert_eq!(ids(), ["2", "3"]);
}

#[test]
fn observations_checked_by_store_state() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let tests = ["t".into()];
    store.save_run(&SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: 1, platform: "local",
        outcome: "pass", output: "", caller: "", group: None,
    }).unwrap();
    let records = store.observations_checked(&tests).unwrap();
    let found = &records[&("t".into(), "k".into())];
    assert_eq!(found.iter().map(|r| (r.id.as_str(), r.outcome.as_str())).collect::<Vec<_>>(), [("1", "pass")]);
    assert!(store.observations_checked(&["other".into()]).unwrap().is_empty());
    store.read::<()>(|_| Err(Unusable::new("offline").to_string()));
    assert!(store.observations_checked(&tests).is_none());

    let expired = Memory::default().with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
    let failed = MissingStore::new(&expired);
    assert!(failed.observations_checked(&tests).is_none());
    assert!(failed.said().unwrap().contains("observations_of"));
}

#[test]
fn observations_of_a_failed_store_is_unusable_and_latches() {
    let expired = Memory::default().with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
    let store = MissingStore::new(&expired);
    let tests = ["t".into()];
    let first = store.observations_of(&tests).expect_err("a failed store read is not an empty answer");
    let reason = Unusable::of(&first).expect("tagged unusable").reason;
    assert!(reason.contains("observations_of"), "{first}");
    assert_eq!(store.unusable_reason().as_deref(), Some(reason.as_str()));
    assert_eq!(store.observations_of(&tests), Err(first));
}

#[test]
fn unusable_reason_latches_on_read() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    assert_eq!(store.unusable_reason(), None);
    store.read::<()>(|_| Err(format!("lookup: {}", Unusable::new("deadline"))));
    assert_eq!(store.unusable_reason().as_deref(), Some("deadline"));
}

#[test]
fn read_write_and_report_by_store_state() {
    let tagged = || format!("lookup: {}", Unusable::new("deadline"));
    for (read, write, value, saved, reason, stopped) in [
        (Ok(3), Ok(7), 3, Ok(7), None, false),
        (Err("row 9".into()), Ok(7), 0, Ok(7), Some("row 9"), false),
        (Err(tagged()), Ok(7), 0, Ok(2), Some("store unusable for this call: deadline"), true),
        (Ok(3), Err("4:disk full".into()), 3, Ok(2), Some("store unusable for this call: disk full"), true),
        (Ok(3), Err("refused".into()), 3, Ok(2), Some("refused"), true),
        (Ok(3), Err("refused: conflict".into()), 3, Err("refused: conflict".into()), None, false),
        (Err("row 9".into()), Err(tagged()), 0, Ok(2), Some("deadline"), true),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        assert_eq!(store.read(|_| read), value, "{reason:?}");
        assert_eq!(store.write(2, |_| write), saved, "{reason:?}");
        assert_eq!(store.unusable(), stopped, "{reason:?}");
        match reason {
            Some(token) => assert!(store.said().unwrap().contains(token), "{token}"),
            None => assert_eq!(store.said(), None),
        }
        if stopped {
            let mut calls = 0;
            assert_eq!(store.read(|_| { calls += 1; Ok(5) }), 0);
            assert_eq!(store.write(4, |_| { calls += 1; Ok(6) }), Ok(4));
            assert_eq!(calls, 0);
        }
    }
}
