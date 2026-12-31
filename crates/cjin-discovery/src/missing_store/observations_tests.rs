// codechi:test zut
use super::observations::read_record;
use super::MissingStore;
use cjin_store::{Deadline, History, Live, Observations, Prune, RecordTime, SavedRun, StoredObservation, StoredOutcome, Unusable};
use std::time::Duration;
use store_memory::Memory;

fn run(key: &str) -> SavedRun<'_> {
    SavedRun { test: "t", key, rows: &[], duration_ms: Some(1), platform: "local", outcome: "pass", output: "log", caller: "", group: None, reason: None }
}

#[test]
fn observation_of() {
    for (case, latched) in [("ready", false), ("latched", true)] {
        let memory = Memory::default();
        let id = memory.save_run(&run("k"), &[]).unwrap();
        let store = MissingStore::new(&memory);
        if latched { store.read::<()>(|_| Err(Unusable::new("offline").to_string())); }
        let expected = if latched { None } else { Some(StoredObservation {
            id: "1".into(), test: "t".into(), key: "k".into(), time: RecordTime::At(1), outcome: StoredOutcome::Result("pass".into()), reason: None,
        }) };
        assert_eq!(store.observation_of(&id), Ok(expected), "{case}");
    }
}

#[test]
fn read_record_latches_only_an_unusable_store() {
    for (error, expected, latched) in [
        ("its output cannot be decoded", Err("its output cannot be decoded".to_string()), None),
        ("lookup: store unusable for this call: deadline", Ok(None), Some("deadline")),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        assert_eq!(read_record::<String>(&store, |_| Err(error.into())), expected, "{error}");
        assert_eq!(store.unusable_reason().as_deref(), latched, "{error}");
    }
}

#[test]
fn record_reads_of_an_unusable_store_give_nothing_and_latch() {
    type Read = fn(&MissingStore) -> bool;
    let reads: [(&str, Read); 2] = [
        ("output_for", |store| store.output_for("1") == Ok(None)),
        ("observation_of", |store| store.observation_of("1") == Ok(None)),
    ];
    for (call, nothing) in reads {
        let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
        let store = MissingStore::new(&memory);
        assert!(nothing(&store), "{call}");
        assert!(store.unusable(), "{call}");
    }
}

#[test]
fn save_runs_made_with() {
    for (case, latched) in [("ready", false), ("latched", true)] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        if latched { store.read::<()>(|_| Err(Unusable::new("offline").to_string())); }
        let tools = vec![("tool".into(), "v1".into())];
        let ids = store.save_runs_made_with(&[run("k1")], "runner", "root", &tools, &[]).unwrap();
        if latched {
            assert_eq!(ids, vec![""], "{case}");
            assert!(memory.observations_of(&["t".into()]).unwrap().is_empty(), "{case}");
            continue;
        }
        assert_eq!(memory.output_for(&ids[0]).unwrap().as_deref(), Some("log"), "{case}");
        memory.save_runs_made_with(&[run("k2")], "runner", "root", &[("tool".into(), "v2".into())], &[]).unwrap();
        memory.prune(&Prune { versions: vec![(("runner".into(), "root".into()), vec![("tool".into(), "v2".into())])], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
        assert_eq!(memory.output_for(&ids[0]).unwrap(), None, "{case}");
    }
}

#[test]
fn save_runs_replacing() {
    for (case, latched) in [("ready", false), ("latched", true)] {
        let memory = Memory::default();
        memory.save_run(&run("old"), &[]).unwrap();
        let store = MissingStore::new(&memory);
        if latched { store.read::<()>(|_| Err(Unusable::new("offline").to_string())); }
        let ids = store.save_runs_replacing(&[run("new")], "runner", "root", &[("tool".into(), "v1".into())], &[("t".into(), vec!["old".into()])], &[], &[]);
        if latched {
            assert_eq!(ids, Ok(vec!["".into()]), "{case}");
            assert_eq!(memory.observations_of(&["t".into()]).unwrap().len(), 1, "{case}");
        } else {
            assert_eq!(ids, Ok(vec!["3".into()]), "{case}");
            let observations = memory.observations_of(&["t".into()]).unwrap();
            assert!(!observations.contains_key(&("t".into(), "old".into())), "{case}");
            assert!(observations.contains_key(&("t".into(), "new".into())), "{case}");
            memory.prune(&Prune { versions: vec![(("runner".into(), "root".into()), vec![("tool".into(), "v2".into())])], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
            assert_eq!(memory.output_for("3").unwrap(), None, "{case}");
        }
    }
}

#[test]
fn clear_tests() {
    for (case, latched) in [("ready", false), ("latched", true)] {
        let memory = Memory::default();
        memory.save_run(&run("k"), &[]).unwrap();
        let store = MissingStore::new(&memory);
        if latched { store.read::<()>(|_| Err(Unusable::new("offline").to_string())); }
        assert_eq!(store.clear_tests(&["t".into()]), Ok(if latched { 0 } else { 1 }), "{case}");
        assert_eq!(memory.observations_of(&["t".into()]).unwrap().is_empty(), !latched, "{case}");
    }
}
