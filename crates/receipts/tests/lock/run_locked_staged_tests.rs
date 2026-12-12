use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::{mpsc, Arc, Barrier};
use std::thread;
use std::time::Duration;

use receipts::{
    open_store, open_store_mode, seal_receipt, seal_receipt_built, Here, Narrowing, PublishError, Receipt, ReceiptKey,
    ReceiptsMode, RunScope, Store, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::store::publish_fixture;
use super::{acquire_lock, run_locked_staged, RunAnswer, RunError, StagedRunOutput};

const INTERVAL: Duration = Duration::from_millis(2);
const DEADLINE: Duration = Duration::from_secs(30);

fn key() -> ReceiptKey {
    ReceiptKey { code: "c0de".into(), definition: "ab12".into() }
}

fn repo() -> TempDir {
    let repo = TempDir::new().unwrap();
    fs::write(repo.path().join("run.log"), b"run log").unwrap();
    repo
}

fn output(store: &Store, repo: &Path, check: &str, started: u64, scope: RunScope) -> StagedRunOutput {
    let staged = store.stage_log_path(&repo.join("run.log")).unwrap();
    let (sealed, test_names) = test_receipt(check, "linux-x86_64", started, Verdict::Proven, &["t::a"]);
    let mut receipt = sealed.receipt;
    receipt.log = staged.log.clone();
    StagedRunOutput { sealed: seal_receipt_built(receipt, "fixture-build"), test_names, scope, staged, results: json!({}) }
}

fn marks(repo: &Path) -> usize {
    fs::read_dir(repo.join(".jin/marks")).map(|entries| entries.count()).unwrap_or(0)
}

#[test]
fn a_second_call_after_the_first_finished_runs_again() {
    let repo = repo();
    let mut store = open_store(repo.path()).unwrap();
    run_locked_staged(&mut store, "unit", &key(), &Narrowing::default(), false, INTERVAL, &mut |_| {},
        |store| Ok(output(store, repo.path(), "unit", 1, RunScope::Whole))).unwrap();
    let calls = Cell::new(0);
    let mut id = None;
    let answer = run_locked_staged(&mut store, "unit", &key(), &Narrowing::default(), false, INTERVAL,
        &mut |_| panic!("the lock was let go"), |store| {
            calls.set(calls.get() + 1);
            let second = output(store, repo.path(), "unit", 2, RunScope::Whole);
            id = Some(second.sealed.receipt.id.clone());
            Ok(second)
        }).unwrap();
    assert_eq!(calls.get(), 1);
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if Some(&receipt.id) == id.as_ref()));
}

#[test]
fn a_failed_run_leaves_no_receipt_and_no_mark() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let error = run_locked_staged(&mut store, "unit", &key(), &Narrowing::default(), false, INTERVAL, &mut |_| {}, |_| Err("boom".to_owned())).unwrap_err();
    assert_eq!(error, RunError::Run("boom".into()));
    assert!(store.receipts("unit").is_empty());
    assert!(!repo.path().join("validation").exists());
    assert_eq!(marks(repo.path()), 0);
}

#[test]
fn a_refused_publish_returns_the_publish_error_and_leaves_no_mark() {
    let repo = repo();
    let mut store = open_store_mode(repo.path(), ReceiptsMode::NotSettled).unwrap();
    let error = run_locked_staged(&mut store, "unit", &key(), &Narrowing::default(), false, INTERVAL, &mut |_| {},
        |store| Ok(output(store, repo.path(), "unit", 1, RunScope::Whole))).unwrap_err();
    assert_eq!(error, RunError::Publish(PublishError::NotSettled));
    assert_eq!(marks(repo.path()), 0);
}

/// Holds the folder lock while the holder's outputs are published, then lets the waiter proceed.
fn waiter_after(holder_outputs: &[StagedRunOutput], narrowing: &Narrowing) -> (RunAnswer, String, usize) {
    let repo = repo();
    let mut store = open_store(repo.path()).unwrap();
    let mut holder = Some(acquire_lock(&store.lock_path(), INTERVAL, &mut |_| {}).unwrap());
    let mut publish = || {
        let mut other = open_store(repo.path()).unwrap();
        for out in holder_outputs {
            publish_fixture(&mut other, &out.sealed, &out.test_names, out.scope, b"run log", &out.results).unwrap();
        }
        drop(holder.take());
    };
    let calls = Cell::new(0);
    let mut own_id = None;
    let answer = run_locked_staged(&mut store, "unit", &key(), narrowing, false, INTERVAL, &mut |_| publish(), |store| {
        calls.set(calls.get() + 1);
        let own = output(store, repo.path(), "unit", 9, RunScope::Whole);
        own_id = Some(own.sealed.receipt.id.clone());
        Ok(own)
    }).unwrap();
    (answer, own_id.unwrap_or_default(), calls.get())
}

#[test]
fn a_caller_that_waited_runs_itself_when_the_holder_made_a_failed_scope_run() {
    let mut holder_output = holder(1, Some("fixture-build"));
    holder_output.scope = RunScope::Failed;
    let (answer, own_id, calls) = waiter_after(&[holder_output], &Narrowing::default());
    assert_eq!(calls, 1);
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == own_id));
}

#[test]
fn a_caller_that_waited_runs_itself_when_the_holders_receipt_is_not_available() {
    let mut holder_output = holder(1, Some("fixture-build"));
    holder_output.sealed.receipt.outcome.verdict = Verdict::NotAvailable;
    holder_output.sealed = seal_receipt_built(holder_output.sealed.receipt, "fixture-build");
    let (answer, own_id, calls) = waiter_after(&[holder_output], &Narrowing::default());
    assert_eq!(calls, 1);
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == own_id));
}

/// A holder's receipt is sealed with the log bytes that its separate store will publish.
fn holder(started: u64, build: Option<&str>) -> StagedRunOutput {
    let repo = repo();
    let store = open_store(repo.path()).unwrap();
    let mut out = output(&store, repo.path(), "unit", started, RunScope::Whole);
    let receipt = out.sealed.receipt;
    out.sealed = match build {
        Some(build) => seal_receipt_built(receipt, build),
        None => seal_receipt(Receipt { build: None, signature: None, ..receipt }),
    };
    out
}

fn holder_with_cargo(started: u64, cargo: &str) -> StagedRunOutput {
    let mut out = holder(started, Some("fixture-build"));
    let mut receipt = out.sealed.receipt;
    receipt.tools = BTreeMap::from([("cargo".to_owned(), cargo.to_owned())]);
    out.sealed = seal_receipt_built(receipt, "fixture-build");
    out
}

fn here_with_cargo(cargo: &str) -> Narrowing {
    let tools = BTreeMap::from([("cargo".to_owned(), cargo.to_owned())]);
    Narrowing { here: Some(Here { platform: "linux-x86_64".into(), tools }), ..Narrowing::default() }
}

#[test]
fn waiting_caller_only_accepts_a_holder_receipt_admitted_by_narrowing() {
    let build_one = Narrowing { build: Some("build-one".into()), ..Narrowing::default() };
    let cases = [
        ("different build", vec![holder(1, Some("build-two"))], build_one.clone(), false),
        ("unsigned under build", vec![holder(1, None)], build_one.clone(), false),
        ("matching build", vec![holder(1, Some("build-one"))], build_one.clone(), true),
        ("unsigned under default", vec![holder(1, None)], Narrowing::default(), false),
        ("newer refused build shadows admitted holder", vec![holder(1, Some("build-one")),
            holder(2, Some("build-two"))], build_one, false),
        ("here with other tool versions", vec![holder_with_cargo(1, "1.80.0")], here_with_cargo("1.81.0"), false),
        ("here with the same tool versions", vec![holder_with_cargo(1, "1.80.0")], here_with_cargo("1.80.0"), true),
    ];
    for (case, holders, narrowing, answered) in cases {
        let holder_id = holders[0].sealed.receipt.id.clone();
        let (answer, own_id, calls) = waiter_after(&holders, &narrowing);
        if answered {
            assert_eq!(calls, 0, "{case}");
            assert!(matches!(answer, RunAnswer::AnsweredByFirst(receipt) if receipt.id == holder_id), "{case}");
        } else {
            assert_eq!(calls, 1, "{case}");
            assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == own_id), "{case}");
        }
    }
}

#[test]
fn parallel_checks_overlap_and_both_publish() {
    let repo = repo();
    let stores = [open_store(repo.path()).unwrap(), open_store(repo.path()).unwrap()];
    let (a_tx, a_rx) = mpsc::channel();
    let (b_tx, b_rx) = mpsc::channel();
    let threads: Vec<_> = stores.into_iter().zip([("a", a_tx, b_rx), ("b", b_tx, a_rx)])
        .map(|(mut store, (check, tx, rx))| {
            let path = repo.path().to_owned();
            thread::spawn(move || {
                run_locked_staged(&mut store, check, &key(), &Narrowing::default(), true, INTERVAL, &mut |_| {}, |store| {
                    tx.send(()).unwrap();
                    rx.recv_timeout(DEADLINE).expect("parallel checks must overlap");
                    Ok(output(store, &path, check, 1, RunScope::Whole))
                }).unwrap()
            })
        }).collect();
    let ids: Vec<_> = threads.into_iter().map(|thread| match thread.join().unwrap() {
        RunAnswer::Ran { receipt, .. } => receipt.id,
        _ => panic!("both checks must run"),
    }).collect();
    let store = open_store(repo.path()).unwrap();
    for (check, id) in ["a", "b"].into_iter().zip(ids) {
        assert!(store.receipts(check).iter().any(|stored| stored.receipt.id == id), "{check}");
    }
}

#[test]
fn parallel_waiter_uses_only_a_matching_key() {
    for same_key in [true, false] {
        let repo = repo();
        let mut store = open_store(repo.path()).unwrap();
        let mut other = open_store(repo.path()).unwrap();
        let mut holder = Some(acquire_lock(&store.check_lock_path("unit"), INTERVAL, &mut |_| {}).unwrap());
        let mut first = output(&other, repo.path(), "unit", 1, RunScope::Whole);
        if !same_key {
            first.sealed.receipt.code.before = "different".into();
            first.sealed.receipt.code.after = "different".into();
            first.sealed = seal_receipt_built(first.sealed.receipt, "fixture-build");
        }
        let first_id = first.sealed.receipt.id.clone();
        let mut first = Some(first);
        let waits = Cell::new(0);
        let calls = Cell::new(0);
        let answer = run_locked_staged(&mut store, "unit", &key(), &Narrowing::default(), true, INTERVAL, &mut |_| {
            waits.set(waits.get() + 1);
            let first = first.take().unwrap();
            other.publish_staged(&first.sealed, &first.test_names, first.scope, first.staged, &first.results).unwrap();
            drop(holder.take());
        }, |store| {
            calls.set(calls.get() + 1);
            Ok(output(store, repo.path(), "unit", 2, RunScope::Whole))
        }).unwrap();
        assert!(waits.get() > 0, "same_key={same_key}");
        if same_key {
            assert_eq!(calls.get(), 0);
            assert!(matches!(answer, RunAnswer::AnsweredByFirst(receipt) if receipt.id == first_id));
        } else {
            assert_eq!(calls.get(), 1);
            assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id != first_id));
        }
    }
}

#[test]
fn parallel_check_ignores_folder_lock() {
    let repo = repo();
    let mut store = open_store(repo.path()).unwrap();
    let _holder = acquire_lock(&store.lock_path(), INTERVAL, &mut |_| {}).unwrap();
    let answer = run_locked_staged(&mut store, "unit", &key(), &Narrowing::default(), true, INTERVAL,
        &mut |_| panic!("parallel checks must not wait for the folder lock"),
        |store| Ok(output(store, repo.path(), "unit", 1, RunScope::Whole))).unwrap();
    assert!(matches!(answer, RunAnswer::Ran { .. }));
}

#[test]
fn non_parallel_check_waits_on_folder_and_own_check_locks() {
    for own_check in [false, true] {
        let repo = repo();
        let mut store = open_store(repo.path()).unwrap();
        let path = if own_check { store.check_lock_path("unit") } else { store.lock_path() };
        let mut holder = Some(acquire_lock(&path, INTERVAL, &mut |_| {}).unwrap());
        let waits = Cell::new(0);
        let answer = run_locked_staged(&mut store, "unit", &key(), &Narrowing::default(), false, INTERVAL, &mut |_| {
            waits.set(waits.get() + 1);
            drop(holder.take());
        }, |store| Ok(output(store, repo.path(), "unit", 1, RunScope::Whole))).unwrap();
        assert!(waits.get() > 0, "own_check={own_check}");
        assert!(matches!(answer, RunAnswer::Ran { .. }), "own_check={own_check}");
    }
}

#[test]
fn non_parallel_check_overlaps_a_different_parallel_check() {
    let repo = repo();
    let mut parallel_store = open_store(repo.path()).unwrap();
    let mut serial_store = open_store(repo.path()).unwrap();
    let (arrived_tx, arrived_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let path = repo.path().to_owned();
    let parallel = thread::spawn(move || {
        run_locked_staged(&mut parallel_store, "p", &key(), &Narrowing::default(), true, INTERVAL, &mut |_| {}, |store| {
            arrived_tx.send(()).unwrap();
            release_rx.recv_timeout(DEADLINE).expect("parallel run must be released");
            Ok(output(store, &path, "p", 1, RunScope::Whole))
        }).unwrap()
    });
    arrived_rx.recv_timeout(DEADLINE).expect("parallel run must start");
    let answer = run_locked_staged(&mut serial_store, "q", &key(), &Narrowing::default(), false, INTERVAL,
        &mut |_| panic!("different parallel check must not block"),
        |store| Ok(output(store, repo.path(), "q", 1, RunScope::Whole))).unwrap();
    release_tx.send(()).unwrap();
    assert!(matches!(answer, RunAnswer::Ran { .. }));
    assert!(matches!(parallel.join().unwrap(), RunAnswer::Ran { .. }));
}

#[test]
fn concurrent_parallel_publishes_keep_every_index_entry() {
    const COUNT: usize = 8;
    for round in 0..3 {
        let repo = repo();
        let stores: Vec<_> = (0..COUNT).map(|_| open_store(repo.path()).unwrap()).collect();
        let barrier = Arc::new(Barrier::new(COUNT));
        let threads: Vec<_> = stores.into_iter().enumerate().map(|(n, mut store)| {
            let path = repo.path().to_owned();
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                let check = format!("check-{n}");
                let scope = if n % 2 == 0 { RunScope::Failed } else { RunScope::Whole };
                let answer = run_locked_staged(&mut store, &check, &key(), &Narrowing::default(), true, INTERVAL,
                    &mut |_| {}, |store| {
                        let result = output(store, &path, &check, 1, scope);
                        barrier.wait();
                        Ok(result)
                    }).unwrap();
                match answer {
                    RunAnswer::Ran { receipt, .. } => (check, receipt.id),
                    _ => panic!("distinct checks must run"),
                }
            })
        }).collect();
        let ids: Vec<_> = threads.into_iter().map(|thread| thread.join().unwrap()).collect();
        let store = open_store(repo.path()).unwrap();
        for (check, id) in ids {
            assert!(store.receipts(&check).iter().any(|stored| stored.receipt.id == id), "round {round}: {check}");
        }
        let bytes = fs::read(repo.path().join(".jin/index.json")).unwrap();
        let _: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    }
}
