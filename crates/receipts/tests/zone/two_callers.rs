use std::{
    fs,
    sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc},
    thread,
    time::Duration,
};

use receipts::{key_of, log_part_from_path, open_store, run_locked_staged, seal_receipt_built, Narrowing, RunAnswer, StagedRunOutput, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

#[test]
fn concurrent_callers_wait_for_one_run_and_receive_one_receipt() {
    let repo = TempDir::new().unwrap();
    let mut first_store = open_store(repo.path()).unwrap();
    let mut second_store = open_store(repo.path()).unwrap();
    let log = repo.path().join("run.log");
    fs::write(&log, b"log").unwrap();
    let (plain, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut plain = plain.receipt;
    plain.log = log_part_from_path(&log).unwrap();
    let first_receipt = seal_receipt_built(plain, "build-one");
    let first_log = log.clone();
    let key = key_of(&first_receipt.receipt);
    let expected_id = first_receipt.receipt.id.clone();
    let first_key = key.clone();
    let calls = Arc::new(AtomicUsize::new(0));
    let first_calls = Arc::clone(&calls);
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let first = thread::spawn(move || {
        run_locked_staged(&mut first_store, "unit", &first_key, &Narrowing::default(), false, Duration::from_millis(20), &mut |_| {}, |store| {
            first_calls.fetch_add(1, Ordering::SeqCst);
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            let staged = store.stage_log_path(&first_log).unwrap();
            assert_eq!(first_receipt.receipt.log, staged.log);
            Ok(StagedRunOutput { sealed: first_receipt, test_names: names, scope, staged, results: json!({}) })
        }).unwrap()
    });
    started_rx.recv_timeout(Duration::from_secs(10)).unwrap();

    let (waiting_tx, waiting_rx) = mpsc::channel();
    let second_calls = Arc::clone(&calls);
    let second = thread::spawn(move || {
        let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 200, Verdict::Proven);
        run_locked_staged(&mut second_store, "unit", &key, &Narrowing::default(), false, Duration::from_millis(20), &mut |_| {
            let _ = waiting_tx.send(());
        }, |store| {
            second_calls.fetch_add(1, Ordering::SeqCst);
            let second_log = log.with_file_name("second.log");
            fs::write(&second_log, b"second").unwrap();
            let staged = store.stage_log_path(&second_log).unwrap();
            let mut plain = sealed.receipt;
            plain.log = staged.log.clone();
            let sealed = seal_receipt_built(plain, "build-one");
            Ok(StagedRunOutput { sealed, test_names: names, scope, staged, results: json!({}) })
        }).unwrap()
    });
    waiting_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    release_tx.send(()).unwrap();
    let first_id = match first.join().unwrap() {
        RunAnswer::Ran { receipt, .. } => receipt.id,
        RunAnswer::AnsweredByFirst(_) => panic!("first caller did not run"),
    };
    let second_id = match second.join().unwrap() {
        RunAnswer::AnsweredByFirst(receipt) => receipt.id,
        RunAnswer::Ran { .. } => panic!("waiting caller ran again"),
    };
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(first_id, expected_id);
    assert_eq!(second_id, expected_id);
}
