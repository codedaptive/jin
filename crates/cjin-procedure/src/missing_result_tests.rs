// codechi:test zut
use crate::missing_result::missing_result;
use cjin_discovery::MissingStore;
use cjin_store::{Deadline, HeldTest, Observations, Receipt, SavedRun};
use std::collections::BTreeMap;
use std::time::Duration;
use store_memory::{Damage, Memory};

#[test]
fn missing_result_by_store_state() {
    let receipt = |result: &str| Receipt {
        node: "zone:a".into(), level: "zut".into(), code: "hash".into(), complete: true,
        files: BTreeMap::new(), outside: BTreeMap::new(), children: vec![],
        tests: vec![HeldTest { test: "t".into(), result: result.into(), outcome: "pass".into() }],
    };
    let run = SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: Some(1), platform: "local",
        outcome: "pass", reason: None, output: "", caller: "", group: None,
    };
    let stored = Memory::default();
    stored.save_run(&run, &[]).unwrap();
    let damaged = Memory::default();
    let id = damaged.save_run(&run, &[]).unwrap();
    assert!(damaged.lose(Damage::Unreadable { id, reason: "bad record".into() }).unwrap());
    let damaged_id = Memory::default();
    let id = damaged_id.save_run(&run, &[]).unwrap();
    assert!(damaged_id.lose(Damage::IdUnreadable { id }).unwrap());
    let expired = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    for (label, memory, result, expected) in [
        ("held result stored", &stored, "1", None),
        ("held result gone", &stored, "2", Some("the result it holds for t is no longer stored")),
        ("store unusable", &expired, "1", Some("the store cannot be used, so the results it holds cannot be checked")),
        ("held result unreadable", &damaged, "1", Some("the result it holds for t cannot be read")),
        ("held result id unreadable", &damaged_id, "1", Some("the result it holds for t cannot be read")),
    ] {
        let missing = MissingStore::new(memory);
        assert_eq!(missing_result(&missing, &receipt(result)).as_deref(), expected, "{label}");
    }
}
