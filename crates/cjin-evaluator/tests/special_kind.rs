// codechi:test zit
#![cfg(unix)]

use cjin_evaluator::Evaluator;
use cjin_rows::{Row, RowSource, OUT, UNREADABLE};
use std::os::unix::fs::symlink;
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
        let eval = Evaluator::new(&repo).with_outside(&[name.to_string()]);
        assert!(eval.declared_outside(path), "{case}");
        let state = eval.now(OUT, name).hash;
        assert!(state.starts_with(UNREADABLE), "{case}: {state}");

        let started = SystemTime::now() + Duration::from_secs(3600);
        let readable = Row::new(OUT, name, "readable");
        assert_eq!(eval.changed_since(&[readable], started), Some(name.to_string()), "{case}");
        let unreadable = Row::new(OUT, name, UNREADABLE);
        assert_eq!(eval.changed_since(&[unreadable], started), None, "{case}");
    }
}
