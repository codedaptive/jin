#[path = "history_tests.rs"]
mod history_tests;

use super::MissingStore;
use cjin_store::{CallerEnv, Deadline, History, ReadOnlyRefusal, Receipt, Receipts, Store, Unusable};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use store_memory::Memory;

macro_rules! digest_rows {
    ($($name:ident: $limit:expr, |$inner:ident, $store:ident, $save:ident| $body:block)*) => {$(
        #[test]
        fn $name() {
            let $inner = Memory::default().with_deadline(Deadline::new($limit));
            let $store = MissingStore::new(&$inner);
            let $save = || {
                let receipt = Receipt::new("core".into(), "zut".into(), "code".into(),
                    Default::default(), Default::default(), vec![], vec![]).unwrap();
                $store.save_receipt_with_config(&receipt, &CallerEnv::new(), "digest-a")
            };
            $body
        }
    )*};
}

digest_rows! {
    digest_round_trip: Deadline::DEFAULT, |memory, store,save| {
        assert_eq!(store.config_digest_of_receipt(&save().unwrap()), Ok(Some("digest-a".into())));
    }
    digest_save_unusable: Duration::ZERO, |memory, store,save| {
        assert!(memory.receipt("probe").is_err());
        assert_eq!(save(), Ok(String::new()));
        assert!(store.unusable());
    }
    digest_read_unusable: Duration::ZERO, |memory, store,_save| {
        assert_eq!(store.config_digest_of_receipt("id"), Ok(None));
        assert!(store.unusable());
    }
}

#[test]
fn first_commit_unusable_marks_the_store() {
    let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    let store = MissingStore::new(&memory);
    let error = store.first_commit().unwrap_err();
    assert!(Unusable::of(&error).is_some(), "{error}");
    assert!(store.unusable());
    assert!(store.read_budget_passed());
    let mut calls = 0;
    assert_eq!(store.read(|_| { calls += 1; Ok(5) }), 0);
    assert_eq!(calls, 0);
    let again = store.first_commit().unwrap_err();
    assert_eq!(Unusable::of(&again).map(|problem| problem.reason), store.unusable_reason());
}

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
fn unread_line_only_while_the_store_is_usable() {
    for (faulted, expected) in [
        (false, Some("The store could not read a record (row 9): the tests it would have answered ran fresh.")),
        (true, None),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        store.read::<()>(|_| Err("row 9".into()));
        if faulted {
            store.read::<()>(|_| Err(Unusable::new("offline").to_string()));
        }
        assert_eq!(store.unread_line().as_deref(), expected, "faulted={faulted}");
    }
}

#[test]
fn read_write_and_report_by_store_state() {
    let tagged = || format!("lookup: {}", Unusable::new("deadline"));
    for (read, write, value, saved, reason, stopped) in [
        (Ok(3), Ok(7), 3, Ok(7), None, false),
        (Err("row 9".into()), Ok(7), 0, Ok(7), Some("row 9"), false),
        (Err(tagged()), Ok(7), 0, Ok(2), Some("store unusable for this call: deadline"), true),
        (Ok(3), Err("4:disk full".into()), 3, Ok(2), Some("store unusable for this call: disk full"), true),
        (Ok(3), Err("refused".into()), 3, Ok(2), Some("refused"), true),
        (Ok(3), Err("refused: conflict".into()), 3, Err("refused: conflict".into()), None, false),
        (Ok(3), Err(ReadOnlyRefusal::new("save_pending").into()), 3,
            Err(ReadOnlyRefusal::new("save_pending").to_string()), None, false),
        (Err("row 9".into()), Err(tagged()), 0, Ok(2), Some("deadline"), true),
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
        } else {
            assert_eq!(store.unusable_reason(), None);
            assert_eq!(store.read(|_| Ok(5)), 5);
        }
    }
}
