// codechi:test zut
use crate::failed_roots::FailedRoots;
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeMap;

#[test]
fn a_case_is_held_when_its_root_or_its_runner_has_ended() {
    let roots = BTreeMap::from([("a".into(), "R".into()), ("b".into(), "R".into()), ("c".into(), "S".into()), ("d".into(), "S".into())]);
    let in_runner = |id: &str, runner: &str| TestCase { id: id.into(), runner: runner.into(), kind: TestKind::Pytest { node: id.into() } };
    let failed = FailedRoots::new(&roots);
    failed.note(&in_runner("a", "A"), "1:build");
    failed.note(&in_runner("c", "C"), "4:python3: pytest: not installed");
    for (case, expected) in [
        (in_runner("b", "B"), true),
        (in_runner("x", "C"), true),
        (in_runner("d", "D"), false),
    ] {
        assert_eq!(failed.contains(&case), expected, "{}", case.id);
    }
}
