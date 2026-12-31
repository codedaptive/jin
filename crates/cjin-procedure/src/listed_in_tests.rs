// codechi:test zut
use crate::listed_in::listed_in;
use cjin_cases::{TestCase, TestKind};

#[test]
fn listed_in_gives_the_deepest_target_that_lists_the_case() {
    let node = |node: &str| TestKind::Pytest { node: node.into() };
    let cargo = TestKind::Cargo { root: "a/crate".into(), kind: "unit".into(), target: "crate".into(), name: "t".into() };
    for (label, kind, targets, expected) in [
        ("the deepest of two", node("a/v2/test_v.py::t"), vec!["a", "a/v2"], Some("a/v2")),
        ("no target holds it", node("b/test_b.py::t"), vec!["a", "a/v2"], None),
        ("a name that only starts the same", node("ab/test_b.py::t"), vec!["a"], None),
        ("a Cargo case by its package", cargo, vec!["a", "a/crate"], Some("a/crate")),
        ("a folder case under a target inside it", node("a/sub/::t"), vec!["b", "a/sub/deep"], Some("a/sub/deep")),
    ] {
        let case = TestCase { id: "r:t".into(), runner: "r".into(), kind };
        assert_eq!(listed_in(&case, targets.into_iter()), expected, "{label}");
    }
}
