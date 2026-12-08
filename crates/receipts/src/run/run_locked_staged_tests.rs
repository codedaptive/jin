use std::cell::Cell;
use std::fs;
use std::path::Path;
use std::sync::{mpsc, Arc, Barrier};
use std::thread;
use std::time::Duration;

use receipts::{open_store, seal_receipt_built, Narrowing, ReceiptKey, RunScope, Store, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use super::{acquire_lock, run_locked_staged, RunAnswer, StagedRunOutput};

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
