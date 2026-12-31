// codechi:test zut
use crate::left_out_roots::left_out_roots;

#[test]
fn names_each_runner_target_once() {
    for (label, roots, blocked, names) in [
        ("duplicate", vec![("py", "tests"), ("py", "tests")], true, vec!["py:tests"]),
        ("two runners", vec![("py", "tests"), ("sh", "tests")], true, vec!["py:tests", "sh:tests"]),
        ("none", vec![], false, vec![]),
    ] {
        let mut findings = Vec::new();
        let pairs = roots.into_iter().map(|(runner, root)| (runner, String::from(root)));
        assert_eq!(left_out_roots(pairs, "zone:a", "zut", &mut findings), blocked, "{label}");
        let actual: Vec<_> = findings.iter().map(|line| line.split_whitespace().next().unwrap()).collect();
        assert_eq!(actual, names, "{label}");
    }
}
