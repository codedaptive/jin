// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode;
use cjin_store::{History, Observations, Unusable};
use cjin_store_db::{open_store, store_path};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const PRUNE_DIR: &str = "CJIN_TEST_KILLED_PRUNE_DIR";

#[test]
#[ignore]
fn hold_prune_lock() {
    let Some(dir) = std::env::var_os(PRUNE_DIR) else { return };
    let path = store_path(dir.as_ref(), "proof");
    let lock = std::fs::File::create(path.with_extension("prune-lock")).unwrap();
    lock.try_lock().unwrap();
    let db = rusqlite::Connection::open(path).unwrap();
    db.execute_batch("BEGIN IMMEDIATE; DELETE FROM observations; DELETE FROM outputs;").unwrap();
    println!("\nlocked");
    io::stdout().flush().unwrap();
    io::copy(&mut io::stdin(), &mut io::sink()).unwrap();
}

#[test]
fn a_prune_killed_mid_walk_leaves_nothing_half_made_and_no_lock() {
    let dir = tempfile::tempdir().unwrap();
    let write = || open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let store = write();
    let ids = ["k1", "k2", "k3", "k4", "k5", "k6", "k7"]
        .map(|key| store.save_run(&support::run(key, "pass", &[]), &[]).unwrap());
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "hold_prune_lock", "--ignored", "--nocapture"])
        .env(PRUNE_DIR, dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn().unwrap();
    assert!(BufReader::new(child.stdout.as_mut().unwrap()).lines().any(|line| line.unwrap() == "locked"));
    let result = store.prune_all(&support::prune());
    assert_eq!(Unusable::of(&result.unwrap_err()).unwrap().reason, Unusable::PRUNE_RUNNING);
    child.kill().unwrap();
    child.wait().unwrap();
    let recovered = write();
    for id in ids {
        assert_eq!(recovered.output_for(&id).unwrap().as_deref(), Some("log"), "{id}");
    }
    assert_eq!(write().prune_all(&support::prune()).unwrap().results, 5);
    let fresh = write();
    fresh.start_call(&support::start(1, 1, "/work")).unwrap();
    assert!(fresh.hold_answered(&[], &[], &[]).is_ok());
}
