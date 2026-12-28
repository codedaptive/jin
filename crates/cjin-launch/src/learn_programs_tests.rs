// codechi:test zut
use super::learn_programs;
use crate::Latch;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Allowance, ChecksPassed, Unbounded};
use cjin_store::BuildReads;
use std::collections::BTreeSet;
use store_memory::Memory;

#[test]
fn programs_are_learned_only_while_the_store_can_write() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let programs = ["git".to_string(), "make".to_string()];
    for (label, refused, expected) in [
        ("writable", false, BTreeSet::from(["git".to_string(), "make".to_string()])),
        ("refused", true, BTreeSet::new()),
    ] {
        let db = Memory::default();
        let latch = Latch::default();
        if refused { latch.refused.set("refused".into()).unwrap(); }
        learn_programs(&db, &case, &programs, (&latch, &Allowance::new(&Unbounded, &ChecksPassed)));
        assert_eq!(db.programs(&case.id).unwrap(), expected, "{label}");
    }
}
