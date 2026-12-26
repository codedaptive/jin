// codechi:test zit
use super::declared_now::declared_now;
use cjin_procedure::Declared;
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

#[test]
fn classifies_absent_files_from_committed_blobs() {
    let dir = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| assert!(Command::new("git").args(args).current_dir(dir.path()).status().unwrap().success(), "{args:?}");
    git(&["init", "-q"]);
    std::fs::create_dir(dir.path().join("tests")).unwrap();
    std::fs::write(dir.path().join("tests/a.rs"), "// codechi:test zit\n").unwrap();
    std::fs::write(dir.path().join("tests/b.rs"), "fn b() {}\n").unwrap();
    std::fs::write(dir.path().join("tests/c.rs"), "// codechi:test zit\n").unwrap();
    git(&["add", "tests/a.rs", "tests/b.rs", "tests/c.rs"]);
    git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "fixture"]);
    git(&["update-index", "--skip-worktree", "tests/a.rs", "tests/b.rs"]);
    for name in ["tests/a.rs", "tests/b.rs", "tests/c.rs"] {
        std::fs::remove_file(dir.path().join(name)).unwrap();
    }
    let mut failed = Vec::new();
    for (name, expected) in [
        ("tests/a.rs", Declared::Listed("zit".into())),
        ("tests/b.rs", Declared::Undeclared),
        ("tests/c.rs", Declared::Undeclared),
        ("tests/never.rs", Declared::Undeclared),
    ] {
        let result = std::panic::catch_unwind(|| {
            let files = BTreeSet::from([name.to_string()]);
            let (actual, unreadable) = declared_now(dir.path(), &files, &["zut".into(), "zit".into()]).unwrap();
            assert_eq!(actual, BTreeMap::from([(name.to_string(), expected)]), "{name}");
            assert!(unreadable.is_empty(), "{name}: {unreadable:?}");
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
