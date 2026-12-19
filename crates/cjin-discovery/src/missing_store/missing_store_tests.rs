use super::MissingStore;
use cjin_store::Unusable;
use store_memory::Memory;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn with_notice_notifies_once_when_store_becomes_unusable() {
    let memory = Memory::default();
    let calls = AtomicUsize::new(0);
    let notice = || { calls.fetch_add(1, Ordering::SeqCst); };
    let store = MissingStore::with_notice(&memory, &notice);
    let failure = format!("lookup: {}", Unusable::new("deadline"));
    assert_eq!(store.read::<i32>(|_| Err(failure.clone())), 0);
    assert_eq!(store.read::<i32>(|_| Err(failure)), 0);
    assert!(store.unusable());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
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
        }
    }
}
