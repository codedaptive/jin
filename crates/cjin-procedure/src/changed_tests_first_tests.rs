// codechi:test zut
use crate::changed_tests_first::changed_tests_first;
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeSet;

#[test]
fn changed_tests_first_moves_the_named_tests_ahead_and_keeps_each_estimate_with_its_test() {
    let case = |node: &str| (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() } }, Vec::new());
    for (first, ids, estimates) in [
        (&[][..], ["py:a", "py:b", "py:c"], [Some(1), None, Some(3)]),
        (&["py:c"][..], ["py:c", "py:a", "py:b"], [Some(3), Some(1), None]),
        (&["py:b", "py:c"][..], ["py:b", "py:c", "py:a"], [None, Some(3), Some(1)]),
    ] {
        let mut to_run = vec![case("a"), case("b"), case("c")];
        let mut durations = vec![Some(1), None, Some(3)];
        let first: BTreeSet<String> = first.iter().map(|id| id.to_string()).collect();
        changed_tests_first(&mut to_run, &mut durations, &first);
        let got: Vec<&str> = to_run.iter().map(|(case, _)| case.id.as_str()).collect();
        assert_eq!((got.as_slice(), durations.as_slice()), (&ids[..], &estimates[..]), "first {first:?}");
    }
}
