// codechi:test zut
use super::run_by_id;
use crate::{prune, Damage, Memory, State};
use cjin_store::{Observation, Observations, RecordTime, SavedRun};

fn save(memory: &Memory, test: &str, key: &str) -> String {
    memory.save_run(&SavedRun {
        test, key, rows: &[], duration_ms: Some(0), platform: "", outcome: "pass",
        reason: None, output: "output", caller: "", group: None,
    }, &[]).unwrap()
}

#[test]
fn saved_and_blanked_ids_resolve_in_key_order() {
    let memory = Memory::default();
    let later = save(&memory, "t", "z");
    let earlier = save(&memory, "t", "a");
    for (id, key) in [(&later, "z"), (&earlier, "a")] {
        let state = memory.0.lock().unwrap();
        let (found_key, run) = run_by_id(&state, id).unwrap();
        assert_eq!((found_key.0.as_str(), found_key.1.as_str(), run.0.id.as_str()), ("t", key, id.as_str()));
    }
    for id in [&later, &earlier] {
        assert_eq!(memory.lose(Damage::IdUnreadable { id: id.clone() }), Ok(true));
        let state = memory.0.lock().unwrap();
        assert!(run_by_id(&state, id).is_none());
        assert!(!state.run_keys.contains_key(id));
    }
    let state = memory.0.lock().unwrap();
    let (key, run) = run_by_id(&state, "").unwrap();
    assert_eq!((key.0.as_str(), key.1.as_str(), run.0.id.as_str()), ("t", "a", ""));
}

#[test]
fn forgotten_run_stays_indexed_but_its_output_is_hidden() {
    let memory = Memory::default();
    let id = save(&memory, "t", "k");
    assert_eq!(memory.clear_tests(&["t".into()]), Ok(1));
    assert_eq!(memory.output_for(&id), Ok(None));
    let state = memory.0.lock().unwrap();
    let (key, run) = run_by_id(&state, &id).unwrap();
    assert_eq!((key.0.as_str(), key.1.as_str(), run.0.id.as_str(), run.1), ("t", "k", "1", true));
}

#[test]
fn prune_unindexes_discarded_runs_and_unused_keys() {
    let mut state = State::default();
    for (time, code, id) in [
        (1, "old", "unused"), (2, "middle", "superseded"), (3, "middle", "readable"),
        (4, "middle", "hides"), (5, "latest", "new"),
    ] {
        let key = ("test".into(), code.into());
        state.index.insert(key.clone(), (Some(1), time));
        let obs = Observation { time: RecordTime::At(time), id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
        state.add_run(key, (obs, false, String::new(), None, time));
    }
    for id in ["unused", "superseded", "hides"] {
        state.unreadable.insert(id.into(), "bad reason".into());
    }
    assert_eq!(prune::prune(&mut state, &Default::default(), &Default::default(), &Default::default(), None, &Default::default()).0, 2);
    for id in ["unused", "superseded"] {
        assert!(run_by_id(&state, id).is_none(), "{id}");
        assert!(!state.run_keys.contains_key(id), "{id}");
    }
    assert!(!state.runs.contains_key(&("test".into(), "old".into())));
    for (id, key) in [("readable", "middle"), ("hides", "middle"), ("new", "latest")] {
        let (found, run) = run_by_id(&state, id).unwrap();
        assert_eq!((found.0.as_str(), found.1.as_str(), run.0.id.as_str()), ("test", key, id));
    }
}

#[test]
fn added_runs_with_the_same_key_are_selected_by_id() {
    let mut state = State::default();
    for (time, id) in [(1, "first"), (2, "second")] {
        let obs = Observation { time: RecordTime::At(time), id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
        state.add_run(("t".into(), "k".into()), (obs, false, String::new(), None, time));
    }
    for id in ["first", "second"] {
        let (key, run) = run_by_id(&state, id).unwrap();
        assert_eq!((key.0.as_str(), key.1.as_str(), run.0.id.as_str()), ("t", "k", id));
    }
}
