use std::fs;
use std::sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc};
use std::thread;
use std::time::Duration;

use tempfile::TempDir;

use super::run_under_lock::run_under_lock;
use crate::{open_store, seal_receipt_built, Narrowing, PublishError, ReceiptKey, RunAnswer, RunError, RunScope, STORE_DIR};
use crate::directory::test_receipt;
use crate::receipt::Verdict;
use serde_json::json;

#[test]
fn refused_publish_survives_failed_mark_cleanup() {
    let repo = TempDir::new().unwrap();
    let result = run_under_lock(
        &mut open_store(repo.path()).unwrap(),
        "unit",
        &ReceiptKey { code: "c0de".into(), definition: "ab12".into() },
        &Narrowing::default(),
        false,
        Duration::from_millis(1),
        &mut |_| {},
        |_| Ok(()),
        |_, ()| {
            let marks = repo.path().join(STORE_DIR).join("marks");
            let mark = fs::read_dir(marks).unwrap().next().unwrap().unwrap().path();
            fs::remove_file(&mark).unwrap();
            fs::create_dir(&mark).unwrap();
            Err(PublishError::NotSettled)
        },
    );
    assert_eq!(result, Err(RunError::Publish(PublishError::NotSettled)));
}

#[test]
fn a_waiter_is_answered_by_a_receipt_published_before_it_opened() {
    let repo = TempDir::new().unwrap();
    fs::write(repo.path().join("run.log"), b"run log").unwrap();
    let (published_tx, published_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (wait_tx, wait_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let calls = Arc::new(AtomicUsize::new(0));
    let path = repo.path().to_owned();
    let holder_done = done_tx.clone();
    let holder = thread::spawn(move || {
        let mut store = open_store(&path).unwrap();
        let answer = run_under_lock(&mut store, "unit", &ReceiptKey { code: "c0de".into(), definition: "ab12".into() },
            &Narrowing::default(), false, Duration::from_millis(2), &mut |_| {}, |store| {
                let staged = store.stage_log_path(&path.join("run.log")).unwrap();
                let (sealed, names) = test_receipt("unit", "linux-x86_64", crate::now_ms(), Verdict::Proven, &["t::a"]);
                let mut receipt = sealed.receipt;
                receipt.log = staged.log.clone();
                Ok((seal_receipt_built(receipt, "fixture-build"), names, staged))
            }, |store, (sealed, names, staged)| {
                let published = store.publish_staged(&sealed, &names, RunScope::Whole, staged, &json!({}))?;
                published_tx.send(sealed.receipt.id.clone()).unwrap();
                release_rx.recv_timeout(Duration::from_secs(120)).unwrap();
                Ok((sealed.receipt, published))
            }).unwrap();
        holder_done.send(Ok(answer)).unwrap();
    });
    let id = published_rx.recv_timeout(Duration::from_secs(120)).expect("holder must publish");
    let path = repo.path().to_owned();
    let waiter_calls = Arc::clone(&calls);
    let waiter = thread::spawn(move || {
        let mut store = open_store(&path).unwrap();
        let mut wait_tx = Some(wait_tx);
        let answer = run_under_lock(&mut store, "unit", &ReceiptKey { code: "c0de".into(), definition: "ab12".into() },
            &Narrowing::default(), false, Duration::from_millis(2), &mut |_| {
                if let Some(tx) = wait_tx.take() { tx.send(()).unwrap(); }
            }, |_| {
                waiter_calls.fetch_add(1, Ordering::SeqCst);
                Err::<(), _>("waiter must not run".to_owned())
            }, |_, ()| unreachable!());
        done_tx.send(answer).unwrap();
    });
    wait_rx.recv_timeout(Duration::from_secs(120)).expect("waiter must report waiting");
    release_tx.send(()).unwrap();
    let first = done_rx.recv_timeout(Duration::from_secs(120)).expect("caller must finish");
    let second = done_rx.recv_timeout(Duration::from_secs(120)).expect("caller must finish");
    holder.join().unwrap();
    waiter.join().unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0, "waiter must not run");
    assert!(matches!((&first, &second), (Ok(RunAnswer::Ran { receipt: a, .. }), Ok(RunAnswer::AnsweredByFirst(b))) | (Ok(RunAnswer::AnsweredByFirst(b)), Ok(RunAnswer::Ran { receipt: a, .. })) if a.id == id && b.id == id));
}
