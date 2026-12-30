// codechi:test zit
mod stand_ins;

use cjin_procedure::{Ask, World};
use cjin_report::{Report, SlowerReason};
use cjin_store::{BuildReads, History, Prune, Receipts};
use stand_ins::{id, Repo};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::SeqCst;

fn snapshot(top: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(top).unwrap() {
        let entry = entry.unwrap();
        let name = PathBuf::from(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            paths.extend(snapshot(&entry.path()).into_iter().map(|(child, bytes)| (name.join(child), bytes)));
            paths.push((name, None));
        } else {
            paths.push((name, Some(std::fs::read(entry.path()).unwrap())));
        }
    }
    paths.sort();
    paths
}

fn read_only<T>(repo: &Repo, state: State, run: impl FnOnce() -> T) -> T {
    repo.listed.lock().unwrap().clear();
    repo.prepared.lock().unwrap().clear();
    repo.peak.store(0, SeqCst);
    repo.materialise();
    let before = snapshot(repo.top());
    for path in ["a/test_one.py", "b/src.py", "Makefile"] {
        let present = before.iter().any(|(name, _)| name == Path::new(path));
        assert_eq!(present, !repo.sparse.iter().any(|file| file == path), "{state:?}: {path}");
    }
    let answer = run();
    assert_eq!(snapshot(repo.top()), before, "{state:?}");
    assert!(repo.listed.lock().unwrap().is_empty(), "{state:?}");
    assert!(repo.prepared.lock().unwrap().is_empty(), "{state:?}");
    assert_eq!(repo.peak.load(SeqCst), 0, "{state:?}");
    answer
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Fresh,
    Holding,
    Edited,
    Failed,
    Partial,
    ListingFailed,
    LeftOut,
}

fn setup(state: State) -> Repo {
    let mut repo = Repo::new();
    std::fs::create_dir_all(repo.top().join("a")).unwrap();
    std::fs::write(repo.top().join("a/src.py"), b"fixture\n").unwrap();
    repo.base.insert("a/src.py".into(), "0".into());
    if state == State::Failed {
        repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    }
    if state == State::Partial {
        repo.edit("a/src.py", "2");
    }
    if !matches!(state, State::Fresh | State::ListingFailed | State::LeftOut) {
        let (report, result) = repo.prove("zut", Some("a"), false, state != State::Partial);
        assert!(result.is_ok(), "{state:?}: {}", report.text());
        if state != State::Partial {
            assert_eq!(report.exit, if state == State::Failed { 1 } else { 0 }, "{state:?}: {}", report.text());
        }
        if state == State::Failed {
            assert!(report.ran.iter().any(|run| run.case.id == id("a/test_one.py") && run.outcome == "fail"));
        } else {
            let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            if state == State::Partial {
                assert_eq!(stand_ins::ran(&report), [id("a/test_one.py")], "{state:?}: {}", report.text());
                assert!(!receipt.complete, "{state:?}: {}", report.text());
            }
        }
    }
    if state == State::Edited {
        repo.edit("a/src.py", "2");
    }
    if state == State::ListingFailed {
        repo.failing.push("py:a".into());
        let (report, result) = repo.prove("zut", Some("a"), false, true);
        assert!(result.is_ok(), "{}", report.text());
        assert!(repo.listed.lock().unwrap().contains(&"py:a".to_string()), "{}", report.text());
        assert_ne!(report.exit, 0, "{}", report.text());
    }
    if state == State::LeftOut {
        repo.sparse = vec!["a/test_one.py".into()];
        let (report, result) = repo.prove("zut", Some("a"), false, true);
        assert!(result.is_ok(), "{}", report.text());
        assert_eq!(report.exit, 4, "{}", report.text());
        assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "{}", report.text());
    }
    repo
}

fn proven_preserves_the_answer_without_writing(state: State, exit: i32) {
    {
        let repo = setup(state);
        let before = repo.store.latest_receipt("zone:a", "zut").unwrap();
        let (report, result, writes) = read_only(&repo, state, || repo.counted_proven("zut", Some("a")));
        assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), before, "{state:?}");
        assert!(writes.is_empty(), "{state:?}: {writes:?} {}", report.text());
        assert_eq!(report.exit, exit, "{state:?}: {}", report.text());
        if state == State::Partial {
            let receipt = before.as_ref().unwrap();
            let line = format!("not proven: zone:a zut: its receipt {} is partial: it holds 1 tests; the rest are not proven. prove --level zut proves it.", &receipt.id()[..12]);
            assert_eq!(receipt.tests.len(), 1, "{}", report.text());
            assert_eq!(report.text().lines().last(), Some(line.as_str()), "{}", report.text());
            assert!(report.text().lines().rev().nth(1).is_some_and(|l| l.ends_with("exit 1")), "{}", report.text());
        }
        let (ordinary, expected) = repo.proven("zut", Some("a"));
        assert_eq!(ordinary.exit, exit, "{state:?}: {}", ordinary.text());
        assert_eq!(report.text(), ordinary.text(), "{state:?}: {}", report.text());
        assert_eq!(result, expected, "{state:?}: {}", report.text());
    }
}

fn plan_preserves_the_latest_receipt_without_writing(state: State) {
    {
        let repo = setup(state);
        let latest = || repo.store.latest_receipt("zone:a", "zut").unwrap().map(|receipt| receipt.id());
        let before = latest();
        let (report, result, writes) = read_only(&repo, state, || repo.counted_prove("zut", Some("a"), true));
        assert!(writes.is_empty(), "{state:?}: {writes:?} {}", report.text());
        assert!(result.is_ok(), "{state:?}: {}", report.text());
        assert_eq!(latest(), before, "{state:?}: {}", report.text());
        let (ordinary, expected) = repo.prove("zut", Some("a"), true, false);
        assert_eq!(report.text(), ordinary.text(), "{state:?}");
        assert_eq!(report.exit, ordinary.exit, "{state:?}");
        assert_eq!(format!("{result:?}"), format!("{expected:?}"), "{state:?}");
    }
}

macro_rules! read_only_cases {
    ($($state:ident: ($proven:ident, $plan:ident, $exit:expr)),+ $(,)?) => {
        $(
            #[test]
            fn $proven() { proven_preserves_the_answer_without_writing(State::$state, $exit); }
            #[test]
            fn $plan() { plan_preserves_the_latest_receipt_without_writing(State::$state); }
        )+
    };
}

read_only_cases! {
    Fresh: (proven_fresh, plan_fresh, 1),
    Holding: (proven_holding, plan_holding, 0),
    Edited: (proven_edited, plan_edited, 1),
    Failed: (proven_failed, plan_failed, 1),
    Partial: (proven_partial, plan_partial, 1),
    ListingFailed: (proven_listing_failed, plan_listing_failed, 1),
    LeftOut: (proven_left_out, plan_left_out, 1),
}

#[test]
fn a_refused_write_is_a_read_only_refusal_that_leaves_the_store_usable() {
    let repo = setup(State::Fresh);
    let before = repo.store.latest_receipt("zone:a", "zut").unwrap();
    assert_eq!(before, None);
    let store = stand_ins::counting::Counting::refusing(&repo.store);
    let mut report = Report::default();
    let result = repo.with_world(|world| {
        let world = World { store: &store, ..*world };
        let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
            because: "asked".into(), jobs: 1, ..Ask::default() };
        cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report).1
    });
    let writes = store.into_writes();
    assert_eq!(writes, ["save_inventory_needing"], "{writes:?}");
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), before);
    let (ordinary, ordinary_result) = repo.prove("zut", Some("a"), false, false);
    assert!(ordinary_result.is_ok(), "{}", ordinary.text());
    assert_eq!(ordinary.exit, 0, "{}", ordinary.text());
    let error = stand_ins::failed(result);
    assert_eq!(error, "4:a write reached a store Jin opened read-only and the store refused it (save_inventory_needing).\ntool fault: internal; slower path: the tests run by their own tool, without Jin");
    assert!(cjin_cases::ToolFault::is_read_only_refusal(&error), "{error}");
    assert_eq!(cjin_cases::ToolFault::from_text(&error).map(|fault| fault.reason), Some("internal".into()), "{error}");
    assert!(report.faults.is_empty(), "{}", report.text());
    assert!(report.wide.is_none(), "{}", report.text());
    assert!(!report.slower_paths.iter().any(|path| path.reason == SlowerReason::StoreUnusable));
    assert!(!report.text().contains("store unusable for this call"), "{}", report.text());
    assert!(!repo.said.lock().unwrap().iter().any(|line| line.contains("store unusable for this call")));
}

macro_rules! refused_prove_rows {
    ($($name:ident: $state:expr, $call:literal;)+) => {
        $(#[test]
        fn $name() {
            let mut repo = setup($state);
            if $call == "clear_tests" {
                repo.ignored.push(id("a/test_one.py"));
            }
            if $call == "clear_pending" {
                repo.store.save_pending(&id("a/test_one.py"), "pending", &[]).unwrap();
            }
            let store = stand_ins::counting::Counting::refusing_from(&repo.store, $call);
            let mut report = Report::default();
            let result = repo.with_world(|world| {
                let world = World { store: &store, ..*world };
                let ask = Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
                    because: "asked".into(), jobs: 1, ..Ask::default() };
                cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report).1
            });
            let writes = store.into_writes();
            assert_eq!(writes.last().map(String::as_str), Some($call), "{writes:?} {}", report.text());
            let error = stand_ins::failed(result);
            assert_eq!(error, format!("4:a write reached a store Jin opened read-only and the store refused it ({}).\ntool fault: internal; slower path: the tests run by their own tool, without Jin", $call));
            let text = format!("{error} {}", report.text());
            assert_eq!(text.matches("a write reached a store Jin opened read-only").count(), 1, "{text}");
            assert!(!text.contains("store not ready"), "{text}");
            assert!(!text.contains("store unusable for this call"), "{text}");
        })+
    };
}

refused_prove_rows! {
    refusal_on_hold_answered: State::Holding, "hold_answered";
    refusal_on_save_receipt_with_config: State::Fresh, "save_receipt_with_config";
    refusal_on_clear_tests: State::Fresh, "clear_tests";
    refusal_on_clear_pending: State::Fresh, "clear_pending";
}

#[test]
fn counting_read_only_build_reads_contract() {
    let memory = store_memory::Memory::default();
    let saved = vec!["b".to_string(), "a".to_string()];
    memory.save_build_writes("unit", &saved).unwrap();
    cjin_store_contract::build_reads_read_only_suite(
        &stand_ins::counting::Counting::refusing(&memory), "unit", &saved,
    );
}

#[test]
fn missing_store_read_only_build_reads_contract() {
    let memory = store_memory::Memory::default();
    let saved = vec!["b".to_string(), "a".to_string()];
    let reads = vec![cjin_rows::Row::new("file", "input", "hash-input")];
    memory.save_build_writes("unit", &saved).unwrap();
    memory.save_build_reads("unit", "artifact", &reads).unwrap();
    let refusing = stand_ins::counting::Counting::refusing(&memory);
    let store = cjin_discovery::MissingStore::new(&refusing);
    assert_eq!(store.save_build_reads("unit", "artifact", &[]), Err("4:a write reached a store Jin opened read-only and the store refused it (save_build_reads).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into()));
    assert_eq!(store.build_reads("unit", "artifact"), Ok(Some(reads)));
    assert_eq!(store.build_writes("unit"), Ok(Some(saved)));
    assert!(!store.unusable());
}

#[test]
fn missing_store_read_only_build_reads_refuse_as_tool_faults() {
    let memory = store_memory::Memory::default();
    let saved = vec!["b".to_string(), "a".to_string()];
    let reads = vec![cjin_rows::Row::new("file", "input", "hash-input")];
    memory.save_build_writes("unit", &saved).unwrap();
    memory.save_build_reads("unit", "artifact", &reads).unwrap();
    let refusing = stand_ins::counting::Counting::refusing(&memory);
    let store = cjin_discovery::MissingStore::new(&refusing);
    assert_eq!(store.build_writes("unit"), Ok(Some(saved.clone())));
    assert_eq!(store.build_reads("unit", "artifact"), Ok(Some(reads.clone())));
    let writes_result = store.save_build_writes("unit", &["replacement".into()]);
    let reads_result = store.save_build_reads("unit", "artifact", &[]);
    assert_eq!(store.build_reads("unit", "artifact"), Ok(Some(reads)));
    assert_eq!(store.build_writes("unit"), Ok(Some(saved)));
    assert!(!store.unusable());
    assert_eq!(writes_result, Err("4:a write reached a store Jin opened read-only and the store refused it (save_build_writes).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into()));
    assert_eq!(reads_result, Ok(()));
}

#[test]
fn missing_store_read_only_prunes_refuse_as_tool_faults() {
    let memory = store_memory::Memory::default();
    let refusing = stand_ins::counting::Counting::refusing(&memory);
    let request = Prune { versions: vec![], live: None };
    let cases: [(fn(&cjin_discovery::MissingStore, &Prune) -> Result<(), String>, &str); 3] = [
        (|store, request| store.prune(request), "4:a write reached a store Jin opened read-only and the store refused it (prune).\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
        (|store, request| store.prune_after_stop(request), "4:a write reached a store Jin opened read-only and the store refused it (prune_after_stop).\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
        (|store, request| store.prune_all(request).map(|_| ()), "4:a write reached a store Jin opened read-only and the store refused it (prune_all).\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
    ];
    for (prune, expected) in cases {
        let store = cjin_discovery::MissingStore::new(&refusing);
        assert_eq!(prune(&store, &request), Err(expected.into()));
        assert_eq!(prune(&store, &request), Ok(()));
        assert!(!store.unusable());
    }
}

#[test]
fn normal_prove_records_the_receipt_write() {
    let repo = setup(State::Fresh);
    let (report, result, writes) = repo.counted_prove("zut", Some("a"), false);
    assert!(result.is_ok(), "{}", report.text());
    assert!(writes.iter().any(|name| name == "save_receipt_with_config"), "{writes:?} {}", report.text());
}
