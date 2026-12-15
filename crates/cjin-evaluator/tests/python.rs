#![cfg(unix)]
use cjin_evaluator::Evaluator;
use cjin_rows::RowSource;
use std::{fs, os::unix::fs::PermissionsExt};

/// Use a private Python search directory. Nothing is installed into the interpreter.
#[test]
fn a_record_change_or_path_reorder_changes_only_the_affected_fingerprint() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let repo = root.join("repo");
    fs::create_dir(&repo).unwrap();
    fs::create_dir(root.join("other")).unwrap();
    let package = root.join("site-packages/item.dist-info");
    fs::create_dir_all(&package).unwrap();
    let file = package.join("RECORD");
    fs::write(&file, "one").unwrap();
    let wrapper = root.join("python");
    let write = |dirs: [&str; 2]| {
        let path = dirs.map(|d| root.join(d).display().to_string()).join(":");
        fs::write(&wrapper, format!("#!/bin/sh\nPYTHONPATH='{path}' exec python3 \"$@\"\n")).unwrap();
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
    };
    write(["site-packages", "other"]);
    let inspect = || {
        let e = Evaluator::new(&repo);
        [wrapper.to_str().unwrap(), "python3"].map(|python| e.python_environment(python, python, &[]).unwrap().row.hash)
    };
    let linked = root.join("installed");
    fs::write(&linked, "a").unwrap();
    std::os::unix::fs::symlink(&linked, package.join("entry_points.txt")).unwrap();
    let initial = inspect();
    fs::write(&linked, "different").unwrap();
    let before = inspect();
    assert_ne!(initial[0], before[0]);
    assert_eq!(initial[1], before[1]);
    fs::write(&file, "two").unwrap();
    let after = inspect();
    assert_ne!(before[0], after[0]);
    assert_eq!(before[1], after[1]);
    write(["other", "site-packages"]);
    assert_ne!(after[0], inspect()[0]);
}

#[test]
fn blanket_session_rows_match_each_old_login_but_observed_reads_are_checked() {
    use cjin_rows::{session, Row, ENV};
    let evaluator = Evaluator::new(std::path::Path::new("."));
    for old in ["first", "second"] {
        let row = Row::new(ENV, "SSH_AUTH_SOCK", old);
        assert_eq!(evaluator.current(&row), old);
        assert_ne!(evaluator.current(&Row::new(session::READ, &row.name, old)), old);
        assert_ne!(evaluator.current(&Row::new(ENV, "CJIN_STABLE_SETTING", old)), old);
    }
}
