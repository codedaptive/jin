// codechi:test zut
use super::{prune_all, Live, Prune, State};
use cjin_store::{Held, HeldTest, Observation, Receipt, RecordTime};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn prune_all_releases_deferred_receipts_and_forgotten_results_after_the_last_hold() {
    let mut state = State::default();
    let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
    state.receipts.push(("proof".into(), receipt));
    state.doomed.insert("proof".into());
    state.receipt_envs.insert("proof".into(), Default::default());
    state.receipt_configs.insert("proof".into(), "digest".into());
    let key = ("test".into(), "code".into());
    state.index.insert(key.clone(), (Some(1), 1));
    let result = Observation { time: RecordTime::At(1), id: "run".into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
    state.add_run(key.clone(), (result, true, String::new(), None, 1));
    let held = Held { receipts: vec!["proof".into()], results: vec!["run".into()], listings: vec![] };
    state.call_holds.insert(1, ("1970-01-01T00:00:00Z".into(), held.clone()));
    state.call_holds.insert(2, ("1970-01-01T00:00:01Z".into(), held));
    let live = Live { folders: vec![], commits: vec![] };
    let request = Prune { live: Some(live.clone()), versions: vec![] };
    for (seconds, count, kept) in [(3601, 0, true), (3602, 1, false), (3603, 0, false)] {
        let removed = prune_all(&mut state, &request, &live, UNIX_EPOCH + Duration::from_secs(seconds), None, &Default::default());
        assert_eq!((removed.receipts, removed.results), (count, count), "{seconds}");
        assert_eq!(state.receipts.iter().any(|(id, _)| id == "proof"), kept);
        assert_eq!(state.doomed.contains("proof"), kept);
        assert_eq!(state.receipt_envs.contains_key("proof"), kept);
        assert_eq!(state.receipt_configs.contains_key("proof"), kept);
        assert_eq!(state.runs.get(&key).is_some_and(|runs| !runs.is_empty()), kept);
    }
}

#[test]
fn prune_keeps_only_the_damage_that_hides_a_kept_result() {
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
    let live = Live { folders: vec![], commits: vec![] };
    let request = Prune { live: Some(live.clone()), versions: vec![] };
    assert_eq!(prune_all(&mut state, &request, &live, UNIX_EPOCH, None, &Default::default()).results, 2);
    assert!(!state.runs.contains_key(&("test".into(), "old".into())));
    let middle = &state.runs[&("test".into(), "middle".into())];
    assert_eq!(middle.iter().map(|r| r.0.id.as_str()).collect::<Vec<_>>(), ["readable", "hides"]);
    assert_eq!(state.unreadable, [("hides".into(), "bad reason".into())].into());
}

#[test]
fn shared_unreadable_id_keeps_its_reason_until_the_last_serial_goes() {
    let mut state = State::default();
    let key = ("b".into(), "k".into());
    let live = Live { folders: vec![], commits: vec![] };
    let request = Prune { live: Some(live.clone()), versions: vec![] };
    state.unreadable.insert(String::new(), "its id cannot be read".into());
    for (test, time, id) in [("a", 1, ""), ("b", 2, ""), ("b", 3, "ok"), ("b", 4, ""), ("b", 5, "new")] {
        let row = (test.into(), "k".into());
        state.index.insert(row.clone(), (Some(1), time));
        let obs = Observation { time: RecordTime::At(time), id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
        state.add_run(row, (obs, false, String::new(), None, time));
        if time == 4 {
            assert_eq!(prune_all(&mut state, &request, &live, UNIX_EPOCH, None, &Default::default()).results, 2);
            assert_eq!(state.runs[&key].iter().map(|r| r.4).collect::<Vec<_>>(), [3, 4]);
            assert_eq!(state.unreadable[""], "its id cannot be read");
        }
    }
    assert_eq!(prune_all(&mut state, &request, &live, UNIX_EPOCH, None, &Default::default()).results, 1);
    assert_eq!(state.runs[&key].iter().map(|r| r.4).collect::<Vec<_>>(), [3, 5]);
    assert!(state.unreadable.is_empty());
}

#[test]
fn a_deferred_root_keeps_neither_children_nor_results_and_takes_no_code_slot() {
    let mut state = State::default();
    for (time, code) in [(1, "old"), (2, "middle"), (3, "latest")] {
        let key = ("test".into(), code.into());
        state.index.insert(key.clone(), (Some(1), time));
        let result = Observation { time: RecordTime::At(time), id: code.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
        state.add_run(key, (result, false, String::new(), None, time));
        for node in ["child", "root"] {
            let receipt = Receipt::new(node.into(), "zut".into(), code.into(), Default::default(), Default::default(),
                vec![], vec![]).unwrap();
            state.receipts.push((format!("{node}-{code}"), receipt));
        }
    }
    let root = Receipt::new("root".into(), "zut".into(), "deferred".into(), Default::default(), Default::default(),
        vec![HeldTest { test: "test".into(), result: "old".into(), outcome: "pass".into() }],
        vec![("child-old".into(), "pass".into())]).unwrap();
    state.receipts.push(("deferred".into(), root));
    state.doomed.insert("deferred".into());
    let held = Held { receipts: vec!["deferred".into()], ..Held::default() };
    state.call_holds.insert(1, ("1970-01-01T00:00:01Z".into(), held));
    let live = Live { folders: vec![], commits: vec![] };
    let request = Prune { live: Some(live.clone()), versions: vec![] };
    let removed = prune_all(&mut state, &request, &live, UNIX_EPOCH + Duration::from_secs(1), None, &Default::default());
    assert_eq!((removed.results, removed.receipts), (1, 2));
    assert_eq!(state.receipts.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(),
        ["child-middle", "root-middle", "child-latest", "root-latest", "deferred"]);
}

#[test]
fn prune_all_empties_each_older_pass_and_reads_the_skip_from_its_own_serial() {
    let mut state = State::default();
    for (code, serial, id, outcome, output) in [
        ("a", 1, "old-1", "pass", "first output"),
        ("a", 2, "old-2", "pass", "second output"),
        ("a", 3, "new", "pass", "new output"),
        ("a", 4, "skip", "error", "the runner did not run exactly one test: 1 skipped"),
        ("b", 5, "failure", "error", "actual failure"),
    ] {
        let key = ("test".into(), code.into());
        state.index.insert(key.clone(), (Some(1), serial));
        let obs = Observation { time: RecordTime::At(serial), id: id.into(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None };
        state.add_run(key, (obs, false, output.into(), None, serial));
    }
    let live = Live { folders: vec![], commits: vec![] };
    let request = Prune { live: Some(live.clone()), versions: vec![] };
    let pruned = prune_all(&mut state, &request, &live, UNIX_EPOCH, None, &Default::default());
    assert_eq!((pruned.results, pruned.outputs), (0, 2));
    assert_eq!(state.runs[&("test".into(), "a".into())].iter().map(|r| (r.0.id.as_str(), r.2.as_str())).collect::<Vec<_>>(),
        [("old-1", ""), ("old-2", ""), ("new", "new output"),
         ("skip", "the runner did not run exactly one test: 1 skipped")]);
    assert_eq!(state.runs[&("test".into(), "b".into())][0].2, "actual failure");
}
