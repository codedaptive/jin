//! A parent can kill a newly spawned child before it reaches main.

use super::{helper_cmd, spec, TempDir, HELPER_ARGS};
use procio::{run_traced, CleanRun, Outcome, UnseenWhy};
use std::{env, fs, os::unix::process::ExitStatusExt, process::Command};

#[test]
fn killing_a_child_at_report_publication_preserves_its_start() {
    let logs = TempDir::new();
    let run = run_traced(&spec(helper_cmd("reap"), &logs), &CleanRun::default());
    let output = fs::read_to_string(logs.path("output.log")).unwrap();
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 }, "{output}");
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
}

#[test]
fn an_empty_published_report_still_loses_the_trace() {
    let logs = TempDir::new();
    let run = run_traced(&spec(helper_cmd("truncate"), &logs), &CleanRun::default());
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 });
    assert!(run.unseen.iter().any(|entry| entry.why == UnseenWhy::ReadLost));
}

pub(super) fn reports() -> std::path::PathBuf {
    let dirs = env::var_os("JIN_TRACE_DIR").unwrap();
    env::split_paths(&dirs).last().unwrap()
}

/// Damage only the nested run's report, leaving the enclosing trace intact.
pub(super) fn truncate() {
    fs::write(reports().join(std::process::id().to_string()), []).unwrap();
}

/// Kill as soon as the child's report appears, including when a scheduler delays the writer.
pub(super) fn reap() {
    let reports = reports();
    for _ in 0..16 {
        let mut child = Command::new(env::current_exe().unwrap())
            .args(HELPER_ARGS)
            .env("JIN_TRACE_HELPER_ROLE", "park")
            .spawn()
            .unwrap();
        let report = reports.join(child.id().to_string());
        let first = loop {
            if let Ok(meta) = fs::metadata(&report) {
                break meta;
            }
            if child.try_wait().unwrap().is_some() {
                break fs::metadata(&report).unwrap();
            }
        };
        child.kill().unwrap();
        assert_eq!(child.wait().unwrap().signal(), Some(9));
        assert_ne!(first.len(), 0, "the child exposed an empty report before its start");
    }
}

#[test]
fn a_child_without_a_start_record_loses_the_trace() {
    let logs = TempDir::new();
    let run = run_traced(&spec(helper_cmd("missing child"), &logs), &CleanRun::default());
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 });
    assert!(run.unseen.iter().any(|u| u.program == env::current_exe().unwrap() && u.why == UnseenWhy::ReadLost));
}

/// Remove the child's report from this trace only after the child exits.
pub(super) fn missing_child() {
    let mut child = Command::new(env::current_exe().unwrap())
        .args(HELPER_ARGS)
        .env("JIN_TRACE_HELPER_ROLE", "done")
        .spawn()
        .unwrap();
    assert!(child.wait().unwrap().success());
    fs::remove_file(reports().join(child.id().to_string())).unwrap();
}
