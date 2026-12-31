// codechi:test zut
use crate::{own_root, RunnerConfig};

#[test]
fn a_listing_belongs_to_its_runners_deepest_configured_root() {
    let runners = [
        RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "a/n".into()], program: None },
        RunnerConfig { name: "other".into(), kind: "pytest".into(), roots: vec!["".into(), "a/b".into()], program: None },
        RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec!["".into(), "crates/a".into()], program: None },
    ];
    for (source, expected) in [
        ("py:a", "py:a"),
        ("py:a/sub", "py:a"),
        ("py:a/n/sub", "py:a/n"),
        ("py:ab/sub", "py:ab/sub"),
        ("py:a/b/sub", "py:a"),
        ("other:sub", "other:."),
        ("rs:.", "rs:."),
        ("rs:crates/a/x", "rs:crates/a"),
        ("rs:", "rs:"),
        ("py:outside/x", "py:outside/x"),
    ] {
        assert_eq!(own_root(&runners, source), expected, "{source}");
    }
}
