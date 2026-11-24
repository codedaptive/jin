use std::cell::Cell;
use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::lookup::Narrowing;
use crate::receipt::{RunScope, Verdict};
use crate::store::{open_store, Published};

use super::{run_exclusive, run_exclusive_narrowed, RunAnswer, RunError, RunOutput};

/// A few milliseconds, so a call that waits is let go at its first report.
pub(crate) const INTERVAL: Duration = Duration::from_millis(2);

/// The key every `test_receipt` has.
pub(crate) fn key() -> ReceiptKey {
    ReceiptKey { code: "c0de".into(), definition: "ab12".into() }
}

pub(crate) fn output(started_ms: u64) -> RunOutput {
    let (sealed, test_names) = test_receipt("unit", "linux-x86_64", started_ms, Verdict::Proven, &["t::a"]);
    RunOutput { sealed, test_names, scope: RunScope::Whole, log: b"log".to_vec(), results: json!({}) }
}

fn marks(repo: &Path) -> usize {
    fs::read_dir(repo.join(".tensile/marks")).map(|entries| entries.count()).unwrap_or(0)
}

#[test]
fn an_uncontended_call_runs_once_and_publishes() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let made = output(1);
    let id = made.sealed.receipt.id.clone();
    let calls = Cell::new(0);
    let answer = run_exclusive(&mut store, "unit", &key(), INTERVAL, &mut |_| panic!("no one holds the lock"), || {
        calls.set(calls.get() + 1);
        Ok(made)
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    match answer {
        RunAnswer::Ran { receipt, published } => {
            assert_eq!(receipt.id, id);
            assert_eq!(published, Published { shared: true, removed: Vec::new() });
        }
        RunAnswer::AnsweredByFirst(_) => panic!("an uncontended call runs"),
    }
    assert!(repo.path().join(format!("validation/tensile/unit/{id}.json")).is_file());
    assert_eq!(store.receipts("unit").len(), 1);
    assert_eq!(marks(repo.path()), 0);
}

#[test]
fn a_second_call_after_the_first_finished_runs_again() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    run_exclusive(&mut store, "unit", &key(), INTERVAL, &mut |_| {}, || Ok(output(1))).unwrap();
    let second = output(2);
    let id = second.sealed.receipt.id.clone();
    let calls = Cell::new(0);
    let answer = run_exclusive(&mut store, "unit", &key(), INTERVAL, &mut |_| panic!("the lock was let go"), || {
        calls.set(calls.get() + 1);
        Ok(second)
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == id));
}

#[test]
fn a_failed_run_leaves_no_receipt_and_no_mark() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let error = run_exclusive(&mut store, "unit", &key(), INTERVAL, &mut |_| {}, || Err("boom".to_owned())).unwrap_err();
    assert_eq!(error, RunError::Run("boom".into()));
    assert!(store.receipts("unit").is_empty());
    assert!(!repo.path().join("validation").exists());
    assert_eq!(marks(repo.path()), 0);
}

#[test]
fn a_caller_that_waited_is_answered_by_the_holders_receipt_and_does_not_run() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let mut holder = Some(acquire_lock(&store.lock_path(), INTERVAL, &mut |_| {}).unwrap());
    let first = output(1);
    let id = first.sealed.receipt.id.clone();
    // The holder publishes from its own store, then lets the lock go, at the waiting caller's first report.
    let mut publish = || {
        let mut other = open_store(repo.path()).unwrap();
        other.publish(&first.sealed, &first.test_names, first.scope, &first.log, &first.results).unwrap();
        drop(holder.take());
    };
    let answer = run_exclusive(&mut store, "unit", &key(), INTERVAL, &mut |_| publish(), || -> Result<RunOutput, String> {
        panic!("a caller answered by the first run does not run")
    })
    .unwrap();
    assert!(matches!(answer, RunAnswer::AnsweredByFirst(receipt) if receipt.id == id));
}

#[test]
fn a_caller_that_waited_runs_itself_when_the_holder_published_nothing() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let mut holder = Some(acquire_lock(&store.lock_path(), INTERVAL, &mut |_| {}).unwrap());
    let made = output(1);
    let id = made.sealed.receipt.id.clone();
    let answer = run_exclusive(&mut store, "unit", &key(), INTERVAL, &mut |_| drop(holder.take()), || Ok(made)).unwrap();
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == id));
}

/// Holds the lock while each of `holder_outputs` is published in order from another store, then lets the lock go, and
/// returns what a waiting caller under `narrowing`, whose own run makes a receipt started at 9, answers, with how many
/// times its run was called. The default narrowing is run_exclusive's own answer.
pub(crate) fn waiter_after(holder_outputs: &[RunOutput], narrowing: &Narrowing) -> (RunAnswer, String, usize) {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let mut holder = Some(acquire_lock(&store.lock_path(), INTERVAL, &mut |_| {}).unwrap());
    let mut publish = || {
        let mut other = open_store(repo.path()).unwrap();
        for out in holder_outputs {
            other.publish(&out.sealed, &out.test_names, out.scope, &out.log, &out.results).unwrap();
        }
        drop(holder.take());
    };
    let own = output(9);
    let own_id = own.sealed.receipt.id.clone();
    let calls = Cell::new(0);
    let answer = run_exclusive_narrowed(&mut store, "unit", &key(), narrowing, INTERVAL, &mut |_| publish(), || {
        calls.set(calls.get() + 1);
        Ok(own)
    })
    .unwrap();
    (answer, own_id, calls.get())
}

#[test]
fn a_caller_that_waited_runs_itself_when_the_holder_made_a_failed_scope_run() {
    let holder_output = RunOutput { scope: RunScope::Failed, ..output(1) };
    let (answer, own_id, calls) = waiter_after(&[holder_output], &Narrowing::default());
    assert_eq!(calls, 1);
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == own_id));
}

#[test]
fn a_caller_that_waited_runs_itself_when_the_holders_receipt_is_not_available() {
    let (sealed, test_names) = test_receipt("unit", "linux-x86_64", 1, Verdict::NotAvailable, &["t::a"]);
    let holder_output = RunOutput { sealed, test_names, scope: RunScope::Whole, log: b"log".to_vec(), results: json!({}) };
    let (answer, own_id, calls) = waiter_after(&[holder_output], &Narrowing::default());
    assert_eq!(calls, 1);
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == own_id));
}
