// codechi:test zut
use crate::failed_roots::FailedRoots;
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeMap;

#[test]
fn a_root_is_the_case_mapping_then_the_cargo_root_then_the_runner() {
    let roots = BTreeMap::from([("mapped".into(), "M".into())]);
    let failed = FailedRoots::new(&roots);
    let cargo = |id: &str| TestCase {
        id: id.into(), runner: "c".into(),
        kind: TestKind::Cargo { root: "pkg".into(), kind: "unit".into(), target: "t".into(), name: id.into() },
    };
    let pytest = TestCase { id: "py".into(), runner: "p".into(), kind: TestKind::Pytest { node: "py".into() } };
    for (case, expected) in [(cargo("mapped"), "M"), (cargo("other"), "pkg"), (pytest, "p")] {
        assert_eq!(failed.root(&case), expected, "{}", case.id);
    }
}
