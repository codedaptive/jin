use std::fs;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

use receipts::{open_store, seal_receipt_built, Narrowing, ReceiptKey, RunAnswer, RunScope, StagedRunOutput, Store, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use super::run_locked_staged;

const INTERVAL: Duration = Duration::from_millis(2);
const DEADLINE: Duration = Duration::from_secs(120);

fn key(code: &str) -> ReceiptKey {
    ReceiptKey { code: code.into(), definition: "ab12".into() }
}

fn output(store: &Store, path: &Path, code: &str, started: u64) -> StagedRunOutput {
    let staged = store.stage_log_path(&path.join("run.log")).unwrap();
    let (sealed, test_names) = test_receipt("unit", "linux-x86_64", started, Verdict::Proven, &["t::a"]);
    let mut receipt = sealed.receipt;
    receipt.code.before = code.into();
    receipt.code.after = code.into();
    receipt.log = staged.log.clone();
    StagedRunOutput { sealed: seal_receipt_built(receipt, "fixture-build"), test_names, scope: RunScope::Whole, staged, results: json!({}) }
}

#[test]
fn waiters_are_served_in_arrival_order() {
    let mut failures = Vec::new();
    for (case, parallel, same_key, rounds) in [("order", false, false, 5), ("parallel order", true, false, 5), ("same key", false, true, 1)] {
        for round in 0..rounds {
            let repo = TempDir::new().unwrap();
            fs::write(repo.path().join("run.log"), b"run log").unwrap();
            let stores: Vec<_> = (0..4).map(|_| open_store(repo.path()).unwrap()).collect();
            let ran = Arc::new(Mutex::new(Vec::new()));
            let (started_tx, started_rx) = mpsc::channel();
            let (release_tx, release_rx) = mpsc::channel();
            let (done_tx, done_rx) = mpsc::channel();
            let mut stores = stores.into_iter();
            let mut holder_store = stores.next().unwrap();
            let holder_path = repo.path().to_owned();
            let holder_done = done_tx.clone();
            let holder = thread::spawn(move || {
                let answer = run_locked_staged(&mut holder_store, "unit", &key("c0de"), &Narrowing::default(), parallel, INTERVAL, &mut |_| {}, |store| {
                    started_tx.send(()).unwrap();
                    release_rx.recv_timeout(DEADLINE).unwrap();
                    Ok(output(store, &holder_path, "c0de", 1))
                }).unwrap();
                holder_done.send(("A", answer)).unwrap();
            });
            started_rx.recv_timeout(DEADLINE).expect("holder must start");
            let mut threads = vec![holder];
            for (index, (name, mut store)) in ["B", "C", "D"].into_iter().zip(stores).enumerate() {
                if same_key && name == "D" { break; }
                let path = repo.path().to_owned();
                let ran = Arc::clone(&ran);
                let done = done_tx.clone();
                let (wait_tx, wait_rx) = mpsc::channel();
                let code = if same_key { "c0de" } else { ["b0de", "d0de", "e0de"][index] };
                threads.push(thread::spawn(move || {
                    let mut wait_tx = Some(wait_tx);
                    let answer = run_locked_staged(&mut store, "unit", &key(code), &Narrowing::default(), parallel, INTERVAL,
                        &mut |_| { if let Some(tx) = wait_tx.take() { tx.send(()).unwrap(); } }, |store| {
                            ran.lock().unwrap().push(name);
                            Ok(output(store, &path, code, index as u64 + 2))
                        }).unwrap();
                    done.send((name, answer)).unwrap();
                }));
                wait_rx.recv_timeout(DEADLINE).expect("waiter must report waiting");
            }
            release_tx.send(()).unwrap();
            let answers: Vec<_> = (0..threads.len()).map(|_| done_rx.recv_timeout(DEADLINE).expect("caller must finish")).collect();
            for thread in threads { thread.join().unwrap(); }
            if same_key {
                let first_id = answers.iter().find_map(|(name, answer)| match (name, answer) {
                    (&"A", RunAnswer::Ran { receipt, .. }) => Some(&receipt.id), _ => None,
                }).expect("holder must run");
                for (name, answer) in &answers {
                    if *name != "A" && !matches!(answer, RunAnswer::AnsweredByFirst(receipt) if &receipt.id == first_id) {
                        failures.push(format!("{case}: {name} did not receive the holder's receipt"));
                    }
                }
                if !ran.lock().unwrap().is_empty() { failures.push(format!("{case}: a waiter ran")); }
            } else {
                let actual = ran.lock().unwrap().clone();
                if actual != ["B", "C", "D"] { failures.push(format!("{case} round {round}: {actual:?}")); }
            }
        }
    }
    let repo = TempDir::new().unwrap();
    fs::write(repo.path().join("run.log"), b"run log").unwrap();
    let stale = repo.path().join(".jin/queue/lock/00000000000000000001-4294967295-0000000000");
    fs::create_dir_all(stale.parent().unwrap()).unwrap();
    fs::write(&stale, b"4294967295\n").unwrap();
    let path = repo.path().to_owned();
    let (done_tx, done_rx) = mpsc::channel();
    let thread = thread::spawn(move || {
        let mut store = open_store(&path).unwrap();
        let answer = run_locked_staged(&mut store, "unit", &key("c0de"), &Narrowing::default(), false, INTERVAL,
            &mut |_| {}, |store| Ok(output(store, &path, "c0de", 1))).unwrap();
        done_tx.send(answer).unwrap();
    });
    let answer = done_rx.recv_timeout(DEADLINE).expect("caller behind dead waiter must finish");
    thread.join().unwrap();
    if !matches!(answer, RunAnswer::Ran { .. }) { failures.push("dead waiter: caller did not run".into()); }
    if stale.exists() { failures.push("dead waiter: stale record remains".into()); }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
