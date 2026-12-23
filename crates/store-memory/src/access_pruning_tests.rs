// codechi:test zit
use super::{execute::execute, Memory, Unusable};
use cjin_store::{BuildReads, Deadline, History, Live, Observations, Prune};
use std::cell::Cell;
use std::sync::{atomic::Ordering, mpsc};
use std::time::Duration;

const RUNNING: &str = "store unusable for this call: a prune is running";

fn during_prune<T>(store: &Memory, action: impl FnOnce() -> T) -> T {
    let pruning = store.clone();
    let (ready, started) = mpsc::channel();
    let (release, done) = mpsc::channel();
    let worker = std::thread::spawn(move || pruning.access_pruning(|snapshot| {
        snapshot.pending.remove("expired");
        ready.send(()).unwrap();
        done.recv().unwrap();
        Ok(())
    }));
    started.recv().unwrap();
    let result = action();
    release.send(()).unwrap();
    worker.join().unwrap().unwrap();
    result
}

#[test]
fn reads_see_the_original_and_prior_writes_survive_the_swap() {
    let store = Memory::default();
    store.save_pending("expired", "old", &[]).unwrap();
    store.save_pending("kept", "new", &[]).unwrap();
    during_prune(&store, || {
        assert_eq!(store.output_for("missing"), Ok(None));
        assert_eq!(store.build_reads("missing", "artifact"), Ok(None));
        let mut findings = store.findings().unwrap();
        findings.sort();
        assert_eq!(findings, [("pending".into(), "new".into()), ("pending".into(), "old".into())]);
    });
    assert_eq!(store.findings().unwrap(), [("pending".into(), "new".into())]);
}

#[test]
fn execute_latches_a_prune_timeout() {
    for call in ["start_call", "build_reads"] {
        let store = Memory::default();
        store.save_build_reads("unit", "artifact", &[]).unwrap();
        let store = store.with_deadline(Deadline::new(Duration::from_millis(50)));
        let first = during_prune(&store, || match call {
            "start_call" => store.start_call(1, 2).map(|_| ()),
            _ => store.build_reads("unit", "artifact").map(|_| ()),
        });
        assert_eq!(first, Err(RUNNING.into()), "{call}");
        assert_eq!(store.start_call(3, 4), Err(RUNNING.into()), "{call}");
        assert_eq!(store.findings(), Err(RUNNING.into()), "{call}");
        assert!(store.0.lock().unwrap().calls.is_empty(), "{call}");
    }
}

#[test]
fn a_second_prune_is_refused_before_the_first_finishes() {
    let store = Memory::default();
    let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    during_prune(&store, || assert_eq!(store.prune_all(&request).unwrap_err(), RUNNING));
    assert_eq!(store.findings(), Err(RUNNING.into()));
}

#[test]
fn a_write_whose_prune_ends_in_its_last_pause_is_kept() {
    let store = Memory::default().with_deadline(Deadline::new(Duration::from_millis(1)));
    store.3.store(true, Ordering::Release);
    let calls = Cell::new(0);
    let result = execute(&store, "save_pending", false, || {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            store.3.store(false, Ordering::Release);
        }
        store.2.held()
    }, |state| {
        state.pending.insert("kept".into(), ("later".into(), vec![]));
        Ok(())
    });
    assert_eq!(result, Ok(()));
    assert_eq!(calls.get(), 2);
    assert_eq!(store.0.lock().unwrap().pending.get("kept"), Some(&("later".into(), vec![])));
    assert_ne!(store.2.held(), Some(Unusable::new(Unusable::PRUNE_RUNNING)));
}

#[test]
fn a_waiting_write_lands_after_the_swap() {
    let store = Memory::default();
    let writer = store.clone();
    let worker = during_prune(&store, || {
        let (entered, waiting) = mpsc::channel();
        let worker = std::thread::spawn(move || execute(&writer, "save_pending", false, || {
            let _ = entered.send(());
            writer.2.held()
        }, |state| {
            state.pending.insert("kept".into(), ("later".into(), vec![]));
            Ok(())
        }));
        waiting.recv().unwrap();
        worker
    });
    worker.join().unwrap().unwrap();
    assert_eq!(store.findings().unwrap(), [("pending".into(), "later".into())]);
}
