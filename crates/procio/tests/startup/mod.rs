// codechi:test zit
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

mod publication;
mod burst;

pub(super) fn child_test() {
    match env::var("JIN_TRACE_HELPER_ROLE").unwrap().as_str() {
        "leftovers" => leave_children(),
        "burst" => burst::burst(),
        "image" => burst::image(),
        "announcements" => burst::announcements(),
        "fork" => publication::fork_child(),
        _ => publication::spawn_child(),
    }
}

/// The second child starts a new group, so only the trace connects it to its root.
fn leave_children() {
    use std::os::unix::process::CommandExt;
    let mut pids = Vec::new();
    for detached in [false, true] {
        let mut cmd = Command::new("/bin/sleep");
        if detached {
            cmd.process_group(0);
        }
        pids.push(cmd.arg("20").spawn().unwrap().id().to_string());
    }
    fs::write(env::var_os("CHILD_PIDS").unwrap(), pids.join(" ")).unwrap();
}

#[test]
fn both_group_and_reparented_children_are_stopped() {
    let logs = TempDir::new();
    let mut cmd = helper_cmd("leftovers");
    cmd.env.push(("CHILD_PIDS".into(), logs.path("pids").into()));
    let run = run_traced(&spec(cmd, &logs), &CleanRun::default());
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 });
    let pids = fs::read_to_string(logs.path("pids")).unwrap();
    for pid in pids.split_whitespace().map(|s| s.parse::<u32>().unwrap()) {
        // SAFETY: signal zero only checks whether the reported process still exists.
        assert_eq!(unsafe { libc::kill(pid as i32, 0) }, -1, "{pid} is still running");
        assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }
}

#[test]
fn a_bad_trace_directory_runs_untraced_and_names_the_fault() {
    let Some(dir) = env::var_os("JIN_START_FIXTURE").map(std::path::PathBuf::from) else {
        let dir = TempDir::new();
        let file = dir.path("file");
        fs::write(&file, "not a directory").unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("JIN_START_FIXTURE", &dir.0)
            .env("TMPDIR", file)
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        for marker in ["ran-inherited", "ran-scratch"] {
            assert!(dir.path(marker).exists(), "{marker}");
        }
        return;
    };
    for (row, scratch_home, marker, log) in [
        ("inherited home", false, "ran-inherited", "log-inherited"),
        ("scratch home", true, "ran-scratch", "log-scratch"),
    ] {
        let marker = dir.join(marker);
        let mut cmd = if scratch_home {
            let mut cmd = procio::Cmd::new("/bin/sh");
            cmd.args.extend(["-c".into(), "printf %s \"$HOME\" > \"$1\"".into(), "sh".into()]);
            cmd
        } else {
            procio::Cmd::new("/usr/bin/touch")
        };
        cmd.args.push(marker.clone().into());
        let clean = CleanRun { scratch_home, ..Default::default() };
        let run = run_traced(&procio::RunSpec::new(cmd, dir.join(log)), &clean);
        assert_eq!(run.report.outcome, Outcome::Exited { code: 0 }, "{row}");
        assert!(run.unseen.iter().any(|e| e.why == UnseenWhy::TracerCannotStart), "{row}");
        assert!(marker.exists(), "{row}");
        if scratch_home {
            let home = fs::read_to_string(marker).unwrap();
            let home = std::path::Path::new(&home);
            assert!(home.is_absolute(), "{row}: {home:?}");
            assert_eq!(home.parent(), Some(std::path::Path::new("/tmp").canonicalize().unwrap().as_path()), "{row}");
        }
    }
}
