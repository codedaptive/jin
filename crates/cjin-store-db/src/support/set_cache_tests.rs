use super::SetCache;
use crate::support::input_owners::tests::Set;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::TypedValue;
use cjin_rows::program_hash;

#[path = "load_tests.rs"]
mod load_tests;

#[test]
fn a_damaged_row_shared_by_two_tests_is_named_once_per_call() {
    let digest = program_hash(b"[3]");
    let mut store = Set {
        kind: TypedValue::Blob(vec![0xff]),
        links: ["z", "a"].into_iter().map(|owner| {
            values(&[("scope", "test"), ("owner", owner), ("key", "k"), ("digest", &digest)], &[])
        }).collect(),
    };
    for call in 1..=2 {
        let mut cache = SetCache::default();
        let mut unread = Vec::new();
        for _ in &store.links {
            assert!(cache.load(&store, &digest, None, &mut unread).unwrap().is_none(), "call {call}");
        }
        assert_eq!(unread.len(), 1, "call {call}");
        assert_eq!(unread[0].unread.name, "a", "call {call}");
        store.links.reverse();
    }
}
