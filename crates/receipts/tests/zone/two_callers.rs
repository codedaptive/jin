use std::{
    sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc},
    thread,
    time::Duration,
};

use receipts::{key_of, open_store, run_exclusive_narrowed, seal_receipt_built, Narrowing, RunAnswer, RunOutput, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

#[test]
fn concurrent_callers_wait_for_one_run_and_receive_one_receipt() {
    let repo = TempDir::new().unwrap();
    let mut first_store = open_store(repo.path()).unwrap();
    let mut second_store = open_store(repo.path()).unwrap();
    let (plain, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let first_receipt = seal_receipt_built(plain.receipt, "build-one");
    let key = key_of(&first_receipt.receipt);
    let expected_id = first_receipt.receipt.id.clone();
    let first_key = key.clone();
    let calls = Arc::new(AtomicUsize::new(0));
    let first_calls = Arc::clone(&calls);
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let first = thread::spawn(move || {
        run_exclusive_narrowed(&mut first_store, "unit", &first_key, &Narrowing::default(), Duration::from_millis(20), &mut |_| {}, || {
            first_calls.fetch_add(1, Ordering::SeqCst);
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            Ok(RunOutput { sealed: first_receipt, test_names: names, scope, log: b"log".to_vec(), results: json!({}) })
        }).unwrap()
    });
    started_rx.recv_timeout(Duration::from_secs(10)).unwrap();

    let (waiting_tx, waiting_rx) = mpsc::channel();
    let second_calls = Arc::clone(&calls);
    let second = thread::spawn(move || {
        let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 200, Verdict::Proven);
        run_exclusive_narrowed(&mut second_store, "unit", &key, &Narrowing::default(), Duration::from_millis(20), &mut |_| {
            let _ = waiting_tx.send(());
        }, || {
            second_calls.fetch_add(1, Ordering::SeqCst);
            Ok(RunOutput { sealed, test_names: names, scope, log: b"second".to_vec(), results: json!({}) })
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
