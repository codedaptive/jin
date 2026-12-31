// codechi:test zut
use crate::walked_roots::walked_roots;
use cjin_cases::RunnerConfig;
use std::collections::BTreeSet;

#[test]
fn walked_roots_sorts_each_runners_roots_in_config_order_of_runners() {
    let runner = |name: &str, roots: &[&str]| RunnerConfig {
        name: name.into(), kind: "pytest".into(), roots: roots.iter().map(|r| (*r).into()).collect(), program: None,
    };
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    let paths = |paths: &[&str]| paths.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let a = paths(&["a"]);
    let a_b = paths(&["a", "b"]);
    let nested = paths(&["pkg/a"]);
    let none: Vec<String> = Vec::new();
    for (label, runners, left_out, folders, scope, expected) in [
        ("sorted from unsorted config", vec![runner("py", &["top", "a", "b"])], set(&[]), set(&[]), None,
            vec!["py:a", "py:b", "py:top"]),
        ("left-out root dropped", vec![runner("py", &["top", "a", "b"])], set(&["a/t.py"]), set(&["a"]), None,
            vec!["py:b", "py:top"]),
        ("two runners keep config order", vec![runner("z", &["y", "x"]), runner("a", &["c", "b"])], set(&[]), set(&[]), None,
            vec!["z:x", "z:y", "a:b", "a:c"]),
        ("one zone keeps its roots and the roots inside it", vec![runner("py", &["top", "a/sub", "a", "b"]), runner("rs", &["a", "b"])],
            set(&[]), set(&[]), Some(a.as_slice()), vec!["py:a", "py:a/sub", "rs:a"]),
        ("two zones keep the roots of both", vec![runner("py", &["top", "a", "b"])], set(&[]), set(&[]), Some(a_b.as_slice()),
            vec!["py:a", "py:b"]),
        ("a root holding the zone is walked", vec![runner("py", &["pkg", "pkg/b", "top"])], set(&[]), set(&[]), Some(nested.as_slice()),
            vec!["py:pkg"]),
        ("a name sharing the zone's prefix is not inside it", vec![runner("py", &["ab", "a"])], set(&[]), set(&[]), Some(a.as_slice()),
            vec!["py:a"]),
        ("an empty scope walks no root", vec![runner("py", &["top", "a", "b"])], set(&[]), set(&[]), Some(none.as_slice()),
            vec![]),
        ("a left-out root stays out of the scope", vec![runner("py", &["a", "b"])], set(&["a/t.py"]), set(&["a"]), Some(a_b.as_slice()),
            vec!["py:b"]),
    ] {
        assert_eq!(walked_roots(&runners, &left_out, &folders, scope), expected, "{label}");
    }
}
