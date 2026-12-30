// codechi:test zut
use crate::unstored_results::unstored_results;
use cjin_discovery::MissingStore;
use cjin_store::{Deadline, HeldTest, Observations, Receipt, SavedRun};
use std::collections::BTreeMap;
use std::time::Duration;
use store_memory::{Damage, Memory};

#[test]
fn unstored_results_by_store_state() {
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
    for (label, memory, held, expected) in [
        ("no held tests", &stored, vec![], Some(vec![])),
        ("stored", &stored, vec![("t", "1")], Some(vec![])),
        ("no result named", &stored, vec![("t", "")], Some(vec![])),
        ("gone, in receipt order", &stored, vec![("z", "7"), ("t", "1"), ("a", "8")], Some(vec![("z", true), ("a", true)])),
        ("store unusable", &expired, vec![("t", "1")], None),
        ("damaged", &damaged, vec![("t", "1"), ("a", "8")], Some(vec![("t", false), ("a", true)])),
        ("damaged id", &damaged_id, vec![("t", "1")], Some(vec![("t", false)])),
    ] {
        let receipt = Receipt {
            node: "zone:a".into(), level: "zut".into(), code: "hash".into(), complete: true,
            files: BTreeMap::new(), outside: BTreeMap::new(), children: vec![],
            tests: held.into_iter().map(|(test, result)| HeldTest {
                test: test.into(), result: result.into(), outcome: "pass".into(),
            }).collect(),
        };
        let expected = expected.map(|tests| tests.into_iter().map(|(test, gone)| (test.to_string(), gone)).collect::<Vec<_>>());
        assert_eq!(unstored_results(&MissingStore::new(memory), &receipt), expected, "{label}");
    }
}
