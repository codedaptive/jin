// codechi:test zit
#![cfg(unix)]

#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "support/repository.rs"]
mod repository;
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/ready_ting.rs"]
mod ready_ting;

use cjin_under_test::cjin_under_test;
use repository::repository;
use scratch_ting::ScratchTing;
use std::process::Stdio;

#[test]
fn a_closed_reader_is_no_fault() {
    let normal_dir = repository(&["zut".to_string()]);
    let closed_dir = repository(&["zut".to_string()]);
    let ting = ScratchTing::new();
    ready_ting::ready_ting(&ting);
    let normal = cjin_under_test(&ting.cjin()).current_dir(normal_dir.path())
        .args(["prove", "--level", "zut", "--json"]).output().unwrap();
    assert_eq!(normal.status.code(), Some(0), "{normal:?}");
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let closed = cjin_under_test(&ting.cjin()).current_dir(closed_dir.path())
        .args(["prove", "--level", "zut", "--json"])
        .stdout(Stdio::from(writer)).stderr(Stdio::piped()).output().unwrap();
    let stderr = String::from_utf8_lossy(&closed.stderr);
    let normal_stderr = String::from_utf8_lossy(&normal.stderr);
    assert_eq!(closed.status.code(), normal.status.code(), "stderr: {stderr}");
    assert!(!stderr.contains("panicked"), "stderr: {stderr}");
    assert_eq!(stderr.lines().filter(|line| line.starts_with("tool fault:")).count(),
        normal_stderr.lines().filter(|line| line.starts_with("tool fault:")).count(), "stderr: {stderr}");
}
