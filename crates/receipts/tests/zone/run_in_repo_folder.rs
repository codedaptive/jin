use std::{fs, sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc}, thread, time::Duration};
use receipts::{log_part_from_path, open_store, run_locked_staged, seal_receipt_built, Narrowing, RunAnswer, StagedRunOutput, RunScope, StartMark};
use serde_json::json;
use tempfile::tempdir;
use crate::git_support::{check, init, key, matching, CHECK};

#[test]
fn two_callers_in_git_folder_run_once_and_share_the_answer() {
    let dir = tempdir().unwrap(); init(dir.path());
    let c = check(CHECK); let k = key(dir.path(), &c);
    let log = dir.path().join("run.log"); fs::write(&log, b"").unwrap();
    let (plain, names) = matching(&k, &c, 100); let mut plain = plain.receipt;
    plain.log = log_part_from_path(&log).unwrap();
    let sealed = seal_receipt_built(plain, "build-one"); let expected = sealed.receipt.id.clone();
    let mut first_store = open_store(dir.path()).unwrap();
    let mut second_store = open_store(dir.path()).unwrap();
    let calls = Arc::new(AtomicUsize::new(0)); let first_calls = Arc::clone(&calls);
    let first_key = k.clone(); let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let first = thread::spawn(move || run_locked_staged(&mut first_store, "unit", &first_key, &Narrowing::default(), false, Duration::from_millis(20), &mut |_| {}, |store| {
        first_calls.fetch_add(1, Ordering::SeqCst); started_tx.send(()).unwrap(); release_rx.recv().unwrap();
        let staged = store.stage_log_path(&log).unwrap(); assert_eq!(sealed.receipt.log, staged.log);
        Ok(StagedRunOutput { sealed, test_names: names, scope: RunScope::Whole, staged, results: json!({}) })
    }).unwrap());
    started_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let (wait_tx, wait_rx) = mpsc::channel(); let second_calls = Arc::clone(&calls);
    let second = thread::spawn(move || run_locked_staged(&mut second_store, "unit", &k, &Narrowing::default(), false, Duration::from_millis(20), &mut |_| { let _ = wait_tx.send(()); }, |_| {
        second_calls.fetch_add(1, Ordering::SeqCst); Err("second caller must not run".into())
    }).unwrap());
    wait_rx.recv_timeout(Duration::from_secs(10)).unwrap(); release_tx.send(()).unwrap();
    let first_id = match first.join().unwrap() { RunAnswer::Ran { receipt, .. } => receipt.id, _ => panic!("first did not run") };
    let second_id = match second.join().unwrap() { RunAnswer::AnsweredByFirst(receipt) => receipt.id, _ => panic!("second ran") };
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(first_id, expected); assert_eq!(second_id, expected);
}

#[test]
fn dead_process_mark_without_receipt_is_unfinished() {
    let dir = tempdir().unwrap(); init(dir.path());
    let k = key(dir.path(), &check(CHECK)); let store = open_store(dir.path()).unwrap();
    let mark = StartMark { check: "unit".into(), key: k.clone(), pid: i32::MAX as u32, started_ms: 1 };
    fs::write(dir.path().join(".jin/marks/dead.json"), serde_json::to_vec(&mark).unwrap()).unwrap();
    assert!(store.receipts("unit").is_empty());
    assert!(store.unfinished("unit", &k));
}
