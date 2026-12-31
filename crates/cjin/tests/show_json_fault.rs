// codechi:test zit
#![cfg(unix)]

#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use cjin_under_test::cjin_under_test;
use scratch_ting::ScratchTing;
use serde_json::json;

#[test]
fn show_json_reports_failures_before_reading_the_store() {
    let rows = [
        (
            "not a repository",
            &["show", "some-id", "--json"][..],
            json!({"kind": "fault", "fault": {"reason": "internal", "slower_path": "the tests run by their own tool, without Jin"}}),
            "tool fault: internal; slower path: the tests run by their own tool, without Jin",
        ),
        (
            "argument refusal",
            &["show", "--json"][..],
            json!({"kind": "fault", "fault": {"reason": "usage", "slower_path": "cjin show --help"}}),
            "tool fault: usage; slower path: cjin show --help",
        ),
    ];
    let mut failed = Vec::new();
    for (name, args, expected, last_line) in rows {
        if std::thread::spawn(move || {
            let dir = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let ting = ScratchTing::new();
            let output = cjin_under_test(&ting.cjin())
                .current_dir(dir.path())
                .env("CJIN_STATE_DIR", state.path())
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_COMMON_DIR")
                .args(args)
                .output().unwrap();
            assert_eq!(output.status.code(), Some(4));
            let stderr = std::str::from_utf8(&output.stderr).unwrap();
            assert_eq!(stderr.lines().filter(|line| !line.trim().is_empty()).last(), Some(last_line));
            let actual: Result<serde_json::Value, _> = serde_json::from_slice(&output.stdout);
            assert!(actual.is_ok(), "stdout must contain one JSON object: {actual:?}");
            assert_eq!(actual.unwrap(), expected);
        }).join().is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
