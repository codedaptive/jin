// codechi:test zut
use super::FailedRoots;
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeMap;

#[test]
fn a_new_record_has_no_failed_root_or_runner() {
    let roots = BTreeMap::from([("a".into(), "R".into())]);
    let failed = FailedRoots::new(&roots);
    let case = TestCase { id: "a".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a".into() } };
    assert!(!failed.contains(&case));
}
