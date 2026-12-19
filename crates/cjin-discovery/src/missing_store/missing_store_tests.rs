use super::MissingStore;
use cjin_store::{Deadline, Observations, Observed, SavedRun, Unusable};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn unusable_at_keeps_the_first_read_failure() {
    let memory = Memory::default();
    let seconds = AtomicU64::new(0);
    let clock = || Duration::from_secs(seconds.load(Ordering::Relaxed));
    let store = MissingStore::on_clock(&memory, &clock);
    store.read(|_| Ok(()));
    assert_eq!(store.unusable_at(), None);
    store.read::<()>(|_| {
        seconds.store(7, Ordering::Relaxed);
        store.read::<()>(|_| Err(Unusable::new("deadline").into()));
        assert_eq!(store.unusable_at(), Some(Duration::from_secs(7)));
        seconds.store(9, Ordering::Relaxed);
        Err(Unusable::new("offline").into())
    });
    assert_eq!(store.unusable_at(), Some(Duration::from_secs(7)));
    assert_eq!(store.unusable_reason().as_deref(), Some("deadline"));
}

#[test]
fn unusable_without_a_clock_has_no_moment() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    store.read::<()>(|_| Err(Unusable::new("deadline").into()));
    assert!(store.unusable());
    assert_eq!(store.unusable_at(), None);
}

#[test]
fn unusable_reason_latches_on_read() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    assert_eq!(store.unusable_reason(), None);
    store.read::<()>(|_| Err(format!("lookup: {}", Unusable::new("deadline"))));
    assert_eq!(store.unusable_reason().as_deref(), Some("deadline"));
}

#[test]
fn observations_of_by_store_state() {
    let readable = Memory::default();
    let id = readable.save_run(&SavedRun {
        test: "test", key: "key", rows: &[], duration_ms: 1, platform: "local",
        outcome: "pass", output: "", caller: "unit", group: None,
    }).unwrap();
    let tests = ["test".into()];
    for (memory, expected) in [
        (Memory::default().with_deadline(Deadline::new(Duration::ZERO)), None),
        (readable, Some(id)),
    ] {
        let store = MissingStore::new(&memory);
        let result = store.observations_of(&tests);
        match expected {
            None => {
                let error = result.unwrap_err();
                let reason = Unusable::of(&error).unwrap().reason;
                assert!(reason.contains("observations_of"));
                assert_eq!(store.unusable_reason(), Some(reason));
                assert_eq!(store.observations_of(&tests), Err(error));
            }
            Some(id) => {
                let observed = result.unwrap();
                let entry = &observed[&("test".into(), "key".into())];
                assert!(matches!(entry, Observed::Read(rows) if rows.len() == 1 && rows[0].id == id));
                assert_eq!(store.said(), None);
            }
        }
    }
}

#[test]
fn read_write_and_report_by_store_state() {
    let tagged = || format!("lookup: {}", Unusable::new("deadline"));
    for (read, write, value, saved, reason, stopped) in [
        (Ok(3), Ok(7), 3, Ok(7), None, false),
        (Err("row 9".into()), Ok(7), 0, Ok(2), Some("store unusable for this call: row 9"), true),
        (Err(tagged()), Ok(7), 0, Ok(2), Some("store unusable for this call: deadline"), true),
        (Ok(3), Err("4:disk full".into()), 3, Ok(2), Some("store unusable for this call: disk full"), true),
        (Ok(3), Err("refused".into()), 3, Ok(2), Some("refused"), true),
        (Ok(3), Err("refused: conflict".into()), 3, Err("refused: conflict".into()), None, false),
        (Err("row 9".into()), Err(tagged()), 0, Ok(2), Some("row 9"), true),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        assert_eq!(store.read(|_| read), value, "{reason:?}");
        assert_eq!(store.write(2, |_| write), saved, "{reason:?}");
        assert_eq!(store.unusable(), stopped, "{reason:?}");
        match reason {
            Some(token) => assert!(store.said().unwrap().contains(token), "{token}"),
            None => assert_eq!(store.said(), None),
        }
        if stopped {
            let mut calls = 0;
            assert_eq!(store.read(|_| { calls += 1; Ok(5) }), 0);
            assert_eq!(store.write(4, |_| { calls += 1; Ok(6) }), Ok(4));
            assert_eq!(calls, 0);
        }
    }
}
