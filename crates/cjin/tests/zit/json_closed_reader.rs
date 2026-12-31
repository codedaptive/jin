// codechi:test zit
#![cfg(unix)]

use crate::ready_ting;

use crate::cjin_under_test::cjin_under_test;
use crate::repository::repository;
use crate::scratch_ting::ScratchTing;
use std::process::Stdio;

#[test]
fn a_closed_reader_is_no_fault() {
    let normal_dir = repository(&["zut".to_string()]);
    let closed_dir = repository(&["zut".to_string()]);
    let ting = ScratchTing::stand_in();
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
    assert_eq!(stderr.lines().filter(|line| line.contains("tool fault:")).count(),
        normal_stderr.lines().filter(|line| line.contains("tool fault:")).count(), "stderr: {stderr}");
}
