use crate::has_stored_result::has_stored_result;
use cjin_store::{Newest, Registrations};

#[test]
fn stored_result_requires_cargo_evidence_or_an_unusable_newest_result() {
    let mut regs = Registrations::default();
    regs.latest_key.insert("lost".into(), Newest::Unusable("lost-key".into()));
    for (id, key) in [("current", "cargo-v3:key"), ("legacy", "old-key")] {
        regs.by_test.entry(id.into()).or_default().insert(key.into(), Default::default());
    }
    for (id, expected) in [("lost", true), ("current", true), ("legacy", false), ("missing", false)] {
        assert_eq!(has_stored_result(&regs, id), expected, "{id}");
    }
}
