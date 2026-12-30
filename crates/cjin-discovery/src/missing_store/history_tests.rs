// codechi:test zut
use super::MissingStore;
use cjin_store::{CallKind, CallStart, Deadline, History, Live, Observations, OpenCall, Prune, SavedRun, Unusable};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn read_window_counts_from_call_start() {
    use std::sync::atomic::{AtomicU64, Ordering};

    for (first, expected) in [("read", 290), ("write", 290), ("no clock", 300)] {
        let memory = Memory::default();
        let seconds = AtomicU64::new(10);
        let clock = || Duration::from_secs(seconds.load(Ordering::Relaxed));
        let store = match first {
            "no clock" => MissingStore::new(&memory),
            _ => MissingStore::on_clock(&memory, &clock),
        };
        let operation = |_: &(dyn cjin_store::Store + Sync)| {
            seconds.store(40, Ordering::Relaxed);
            Ok(())
        };
        match first {
            "write" => store.write((), operation).unwrap(),
            _ => store.read(operation),
        }
        seconds.store(60, Ordering::Relaxed);
        store.findings().unwrap();
        assert_eq!(store.store_window(Duration::from_secs(300)), Duration::from_secs(expected), "{first}");
    }
}

#[test]
fn read_window_only_lifts_a_read_budget_stop() {
    for (case, lifts) in [("fault", false), ("budget", true)] {
        let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
        if case == "fault" {
            memory.start_call(&CallStart { pid: 1, started_ms: 1, folder: "/work/top".into(), commit: None, kind: CallKind::Prove }).unwrap();
            let _ = memory.save_pending("test", "reason", &[]);
        }
        let clock = || Duration::from_secs(7);
        let store = MissingStore::on_clock(&memory, &clock);
        store.findings().unwrap();
        assert!(store.unusable(), "{case}");
        assert_eq!(store.unusable_at(), Some(Duration::from_secs(7)), "{case}");
        assert_eq!(store.read_budget_passed(), lifts, "{case}");
        assert_eq!(store.read_window(Duration::ZERO), lifts, "{case}");
        assert_eq!(store.unusable(), !lifts, "{case}");
        assert_eq!(store.unusable_at(), if lifts { None } else { Some(Duration::from_secs(7)) }, "{case}");
    }
}

macro_rules! latch_precedence {
    ($name:ident, $budget_first:literal) => {
        #[test]
        fn $name() {
            let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
            let store = MissingStore::new(&memory);
            if $budget_first {
                assert!(memory.findings().is_err());
                store.mark_unusable(Unusable::new("read budget passed"), false);
                assert_eq!(store.unusable_reason().as_deref(), Some("read budget passed"));
                assert!(store.read_budget_passed());
                store.mark_unusable(Unusable::new("disk full"), true);
            } else {
                store.write((), |_| Err("4:disk full".into())).unwrap();
                assert!(memory.findings().is_err());
                store.mark_unusable(Unusable::new("read budget passed"), false);
            }
            assert_eq!(store.unusable_reason().as_deref(), Some("disk full"));
            assert!(!store.read_budget_passed());
            assert!(!store.read_window(Duration::ZERO));
            let prune = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
            assert_eq!(store.prune_after_stop(&prune), Err(Unusable::new("disk full").to_string()));
        }
    };
}
latch_precedence!(plain_fault_replaces_budget_latch, true);
latch_precedence!(budget_latch_does_not_replace_plain_fault, false);

#[test]
fn prune_after_stop_by_latch() {
    let prune = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    for (case, refused) in [("plain", Some("disk full")), ("fault", Some("offline")), ("budget", None)] {
        let memory = Memory::default();
        let run = |key| SavedRun {
            test: "t", key, rows: &[], duration_ms: Some(1), platform: "local",
            outcome: "pass", output: "log", caller: "", group: None, reason: None,
        };
        let id = memory.save_run(&run("k1"), &[]).unwrap();
        for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
            memory.save_run(&run(key), &[]).unwrap();
        }
        let store = MissingStore::new(&memory);
        match case {
            "plain" => store.write((), |_| Err("4:disk full".into())).unwrap(),
            "fault" => store.read::<()>(|_| Err(Unusable::new("offline").to_string())),
            _ => {
                let expired = memory.clone().with_deadline(Deadline::new(Duration::ZERO));
                store.read(|_| expired.findings());
            }
        }
        assert_eq!(store.prune_after_stop(&prune), refused.map_or(Ok(()), |r| Err(Unusable::new(r).to_string())), "{case}");
        if refused.is_none() {
            assert!(memory.read_window(Deadline::DEFAULT));
        }
        assert_eq!(memory.output_for(&id).unwrap().as_deref(), refused.map(|_| "log"), "{case}");
    }
}

#[test]
fn prune_all_refuses_a_faulted_store() {
    let prune = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    for (case, refused) in [("plain", "disk full"), ("fault", "offline")] {
        let memory = Memory::default();
        let run = |key| SavedRun {
            test: "t", key, rows: &[], duration_ms: Some(1), platform: "local",
            outcome: "pass", output: "log", caller: "", group: None, reason: None,
        };
        let id = memory.save_run(&run("k1"), &[]).unwrap();
        for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
            memory.save_run(&run(key), &[]).unwrap();
        }
        let store = MissingStore::new(&memory);
        match case {
            "plain" => store.write((), |_| Err("4:disk full".into())).unwrap(),
            _ => store.read::<()>(|_| Err(Unusable::new("offline").to_string())),
        }
        assert_eq!(store.prune_all(&prune).map(|_| ()), Err(Unusable::new(refused).to_string()), "{case}");
        assert_eq!(memory.output_for(&id).unwrap().as_deref(), Some("log"), "{case}");
    }
}

#[test]
fn prune() {
    for (case, refused) in [("ready", None), ("plain", Some("disk full")), ("fault", Some("offline")), ("budget", None)] {
        let memory = Memory::default();
        let run = |key| SavedRun { test: "t", key, rows: &[], duration_ms: Some(1), platform: "local", outcome: "pass", output: "log", caller: "", group: None, reason: None };
        let id = memory.save_run(&run("k1"), &[]).unwrap();
        for key in ["k2", "k3", "k4", "k5", "k6", "k7"] { memory.save_run(&run(key), &[]).unwrap(); }
        let store = MissingStore::new(&memory);
        match case {
            "plain" => store.write((), |_| Err("4:disk full".into())).unwrap(),
            "fault" => store.read::<()>(|_| Err(Unusable::new("offline").to_string())),
            "budget" => {
                let expired = memory.clone().with_deadline(Deadline::new(Duration::ZERO));
                store.read(|_| expired.findings());
                assert!(memory.read_window(Deadline::DEFAULT));
            }
            _ => ()
        }
        let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
        assert_eq!(store.prune(&request), refused.map_or(Ok(()), |r| Err(Unusable::new(r).to_string())), "{case}");
        assert_eq!(memory.output_for(&id).unwrap().as_deref(), refused.map(|_| "log"), "{case}");
    }
}

#[test]
fn prune_inner_error_keeps_the_store_usable() {
    let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    memory.start_call(&CallStart { pid: 1, started_ms: 1, folder: "/work/top".into(), commit: None, kind: CallKind::Prove }).unwrap();
    memory.save_pending("test", "reason", &[]).unwrap();
    let store = MissingStore::new(&memory);
    let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
    let inner = memory.prune(&request);
    assert!(inner.is_err());
    assert_eq!(store.prune(&request), inner);
    assert!(!store.unusable());
    assert_eq!(store.read(|_| Ok(7)), 7);
}

macro_rules! refused_prune_rows {
    ($($name:ident: $method:ident;)+) => {
        $(#[test]
        fn $name() {
            let inner = super::missing_store_tests::FirstCommitFailure("unused".into());
            let store = MissingStore::new(&inner);
            assert!(store.write((), |_| Err(cjin_store::ReadOnlyRefusal::new("save_pending").into())).is_err());
            let request = Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) };
            assert_eq!(store.$method(&request).map(|_| ()), Ok(()));
        })+
    };
}

refused_prune_rows! {
    prune_skips_after_write_refusal: prune;
    prune_after_stop_skips_after_write_refusal: prune_after_stop;
    prune_all_skips_after_write_refusal: prune_all;
}

#[test]
fn unclosed_calls() {
    for (case, latched) in [("ready", false), ("latched", true)] {
        let memory = Memory::default();
        memory.start_call(&CallStart { pid: 42, started_ms: 123, folder: "/work/top".into(), commit: None, kind: CallKind::Prove }).unwrap();
        memory.save_pending("test", "reason", &[]).unwrap();
        let store = MissingStore::new(&memory);
        if latched { store.read::<()>(|_| Err(Unusable::new("offline").to_string())); }
        let expected = if latched { vec![] } else { vec![OpenCall { id: 1, pid: 42, started_ms: 123 }] };
        assert_eq!(store.unclosed_calls(), Ok(expected), "{case}");
    }
}

#[test]
fn prune_all_forwards_to_the_inner_store() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let prune = Prune { versions: vec![], live: None };
    assert_eq!(store.prune_all(&prune).unwrap_err(), "prune_all: git did not name the live folders and branches; nothing removed");
    assert!(!store.unusable());
}
