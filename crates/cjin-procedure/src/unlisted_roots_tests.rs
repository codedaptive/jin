// codechi:test zut
use crate::left_out_paths::LeftOutPaths;
use crate::unlisted_roots::unlisted_roots;
use cjin_cases::RunnerConfig;
use std::collections::BTreeSet;

#[test]
fn unlisted_roots_keeps_walked_roots_not_listed_in_walked_order() {
    let runner = |name: &str, roots: &[&str]| RunnerConfig {
        name: name.into(), kind: "pytest".into(), roots: roots.iter().map(|r| (*r).into()).collect(), program: None,
    };
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    let paths = |left_out: &[&str], folders: &[&str]| LeftOutPaths {
        left_out: set(left_out), tracked: BTreeSet::new(), folders: set(folders),
    };
    let zone_a = vec!["a".to_string()];
    let zones_a_b = vec!["a".to_string(), "b".to_string()];
    let nothing: Vec<String> = Vec::new();
    for (label, runners, left_out, listed, refused, scope, expected) in [
        ("nothing listed keeps every walked root", vec![runner("py", &["top", "a", "b"])], paths(&[], &[]), set(&[]), set(&[]), None,
            vec!["py:a", "py:b", "py:top"]),
        ("listed roots dropped", vec![runner("py", &["top", "a", "b"])], paths(&[], &[]), set(&["py:a", "py:top"]), set(&[]), None,
            vec!["py:b"]),
        ("every root listed is empty", vec![runner("py", &["a", "b"])], paths(&[], &[]), set(&["py:a", "py:b"]), set(&[]), None,
            vec![]),
        ("left-out root excluded", vec![runner("py", &["top", "a", "b"])], paths(&["a/t.py"], &["a"]), set(&[]), set(&[]), None,
            vec!["py:b", "py:top"]),
        ("two runners keep walked order", vec![runner("z", &["y", "x"]), runner("a", &["c", "b"])], paths(&[], &[]),
            set(&["z:y"]), set(&[]), None, vec!["z:x", "a:b", "a:c"]),
        ("a zone's call names only that zone's roots", vec![runner("py", &["top", "a", "b"]), runner("rs", &["a"])], paths(&[], &[]),
            set(&[]), set(&[]), Some(zone_a.as_slice()), vec!["py:a", "rs:a"]),
        ("a zone's call drops its listed root", vec![runner("py", &["top", "a", "a/other", "b"])], paths(&[], &[]),
            set(&["py:a"]), set(&[]), Some(zone_a.as_slice()), vec!["py:a/other"]),
        ("the touched zones' roots, the one saved left out", vec![runner("py", &["top", "a", "b"])], paths(&[], &[]),
            set(&["py:a"]), set(&[]), Some(zones_a_b.as_slice()), vec!["py:b"]),
        ("a scope holding no root names none", vec![runner("py", &["top", "a", "b"])], paths(&[], &[]),
            set(&[]), set(&[]), Some(nothing.as_slice()), vec![]),
        ("a root its own failure or fault left unlisted is not named", vec![runner("py", &["top", "a", "b"])], paths(&[], &[]),
            set(&["py:a"]), set(&["py:b"]), None, vec!["py:top"]),
    ] {
        assert_eq!(unlisted_roots(&runners, &left_out, &listed, &refused, scope), expected, "{label}");
    }
}
