// codechi:test zit
#![cfg(unix)]

use cjin_evaluator::Evaluator;
use cjin_rows::{Row, RowSource, LIST, OUT, STAT, UNREADABLE};
use cjin_tree::CommitTree;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::process::Command;
use std::time::{Duration, SystemTime};

#[test]
fn declared_outside_fifo_and_link_are_unreadable() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let repo = root.join("repo");
    std::fs::create_dir(&repo).unwrap();
    let fifo = root.join("fifo");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let link = root.join("link");
    symlink(&fifo, &link).unwrap();

    for (case, path) in [("fifo", &fifo), ("link to fifo", &link)] {
        let name = path.to_str().unwrap();
        let eval = Evaluator::new(&repo).with_outside(&[name.to_string()], None);
        assert!(eval.declared_outside(path), "{case}");
        let state = eval.now(OUT, name).hash;
        assert!(state.starts_with(UNREADABLE), "{case}: {state}");
        let rows = eval.rows_from_reads(&[path.clone()].into(), &Default::default(), &Default::default(), &Default::default(), &Default::default()).rows;
        assert_eq!(rows.len(), 1, "{case}");
        assert_eq!(rows[0].kind, OUT, "{case}");
        assert_eq!(rows[0].name, name, "{case}");
        assert!(rows[0].hash.starts_with(UNREADABLE), "{case}: {rows:?}");

        let started = SystemTime::now() + Duration::from_secs(3600);
        let readable = Row::new(OUT, name, "readable");
        assert_eq!(eval.changed_since(&[readable], started, None), Some(name.to_string()), "{case}");
        let unreadable = Row::new(OUT, name, UNREADABLE);
        assert_eq!(eval.changed_since(&[unreadable], started, None), None, "{case}");
    }
}

#[test]
fn a_fifo_listed_in_a_live_worktree_is_unreadable_and_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::write(top.join("file"), "x").unwrap();
    assert!(Command::new("mkfifo").arg(top.join("fifo")).status().unwrap().success());
    let eval = Evaluator::with_visible(&top, CommitTree::from_paths(["file".to_string()].iter()), &Default::default());

    let whole = eval.now(LIST, "fifo").hash;
    let without_leftover = eval.current(&Row::new(LIST, "fifo", "digest/leftover"));
    let stat = eval.now(STAT, "fifo").hash;
    let file_listing = eval.now(LIST, "file").hash;
    for (case, state) in [("whole listing", whole), ("listing without a leftover", without_leftover), ("existence", stat), ("listing of a file", file_listing)] {
        assert!(state.starts_with(UNREADABLE), "{case}: {state}");
    }
    let started = SystemTime::now() + Duration::from_secs(3600);
    assert_eq!(eval.changed_since(&[Row::new(LIST, "fifo", UNREADABLE)], started, None), None);
    assert_eq!(eval.changed_since(&[Row::new(LIST, "file", UNREADABLE)], started, None), None);
    assert_eq!(eval.changed_since(&[Row::new(STAT, "fifo", "f")], started, None), Some("fifo".to_string()));
}

#[test]
fn a_folder_listed_in_a_live_worktree_that_jin_may_not_list_is_unreadable_and_changed() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::write(top.join("file"), "x").unwrap();
    let locked = top.join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::write(locked.join("inner"), "x").unwrap();
    let eval = Evaluator::with_visible(&top, CommitTree::from_paths(["file".to_string(), "locked/inner".to_string()].iter()), &Default::default());
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

    let whole = eval.now(LIST, "locked").hash;
    let without_leftover = eval.current(&Row::new(LIST, "locked", "digest/leftover"));
    let started = SystemTime::now() + Duration::from_secs(3600);
    let changed = eval.changed_since(&[Row::new(LIST, "locked", UNREADABLE)], started, None);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();

    for (case, state) in [("whole listing", whole), ("listing without a leftover", without_leftover)] {
        assert!(state.starts_with(UNREADABLE), "{case}: {state}");
    }
    assert_eq!(changed, Some("locked".to_string()), "unreadable listing");
}
