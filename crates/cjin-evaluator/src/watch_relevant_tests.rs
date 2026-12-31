// codechi:test zut
use super::relevant;
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn relevant_checks_each_prefix_against_the_walk_rule() {
    let top = Path::new("worktree");
    let empty = BTreeSet::new();
    let tracked = BTreeSet::from([".github/w.yml".to_string()]);
    for (rel, files, include_cache_dir, expected) in [
        (".venv/lib/x.py", Some(&empty), false, None),
        (".venv/lib/x.py", None, false, None),
        (".mypy_cache/CACHEDIR.TAG", None, false, None),
        (".github/w.yml", None, false, None),
        ("target/x", None, false, None),
        ("target-x/y", None, false, Some("target-x/y")),
        ("Pkg/.build/k", None, false, None),
        ("lib/__pycache__", None, true, Some("lib/__pycache__")),
        ("lib/__pycache__/a.pyc", None, true, None),
        (".github/w.yml", Some(&tracked), false, Some(".github/w.yml")),
    ] {
        let actual = relevant(top, &top.join(rel), files, include_cache_dir);
        assert_eq!(actual.as_deref(), expected, "{rel} tracked={files:?}");
    }
}
