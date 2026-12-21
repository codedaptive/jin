// codechi:test zut
use super::MissingStore;
use cjin_store::{Deadline, History, Live, Observations, Prune, SavedRun, Unusable};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn read_window_only_lifts_a_read_budget_stop() {
    for (case, lifts) in [("fault", false), ("budget", true)] {
        let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
        if case == "fault" {
            memory.start_call(1, 1).unwrap();
        }
        let store = MissingStore::new(&memory);
        store.findings().unwrap();
        assert!(store.unusable(), "{case}");
        assert_eq!(store.read_budget_passed(), lifts, "{case}");
        assert_eq!(store.read_window(Duration::ZERO), lifts, "{case}");
        assert_eq!(store.unusable(), !lifts, "{case}");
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
            test: "t", key, rows: &[], duration_ms: 1, platform: "local",
            outcome: "pass", output: "log", caller: "", group: None,
        };
        let id = memory.save_run(&run("k1")).unwrap();
        memory.forget_test("t", &["k1".into()]).unwrap();
        for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
            memory.save_run(&run(key)).unwrap();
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
