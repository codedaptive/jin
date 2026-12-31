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

pub(super) fn missing_child() {
    let mut pids = Vec::new();
    for _ in 0..5 {
        let mut child = Command::new(env::current_exe().unwrap())
            .args(HELPER_ARGS)
            .env("JIN_TRACE_HELPER_ROLE", "done")
            .spawn()
            .unwrap();
        assert!(child.wait().unwrap().success());
        let report = match fs::read(reports().join(std::process::id().to_string())) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            result => result.unwrap(),
        };
        if holds_no_start(&report, child.id()) {
            pids.push(child.id());
            continue;
        }
        fs::remove_file(reports().join(child.id().to_string())).unwrap();
        return;
    }
    panic!("Every try's child got a no-start record from the 100 ms start wait: {pids:?}");
}

fn holds_no_start(mut report: &[u8], pid: u32) -> bool {
    let target = format!("{pid}\0");
    while let Some((&kind, fields)) = report.split_first() {
        let count = match kind {
            b'S' | b'R' | b'C' | b'W' | b'T' | b'L' => 2,
            b'X' | b'B' => 3,
            b'Y' | b'D' => 4,
            b'N' if fields.starts_with(target.as_bytes()) => return true,
            b'N' => 1,
            b'F' => 0,
            _ => return false,
        };
        report = fields;
        for _ in 0..count {
            let Some(end) = report.iter().position(|&byte| byte == 0) else { return false };
            report = &report[end + 1..];
        }
    }
    false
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
fn a_bad_trace_directory_runs_the_command_untraced() {
    let Some(dir) = env::var_os("JIN_START_FIXTURE").map(std::path::PathBuf::from) else {
        let dir = TempDir::new();
        let file = dir.path("file");
        fs::write(&file, "not a directory").unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("JIN_START_FIXTURE", &dir.0)
            .env("TMPDIR", file).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        assert!(dir.path("ran").exists());
        return;
    };
    let mut cmd = procio::Cmd::new("/usr/bin/touch");
    cmd.args.push(dir.join("ran").into());
    let run = run_traced(&procio::RunSpec::new(cmd, dir.join("log")), &CleanRun::default());
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 });
    assert!(dir.join("ran").exists());
    assert!(run.unseen.iter().any(|e| matches!(&e.why, UnseenWhy::TracerCannotStart(Some(reason))
        if reason.starts_with("could not make the trace folder: ") && reason.contains("(os error"))));
}

#[test]
fn a_bad_scratch_home_reports_no_temp_folder_without_a_tracer_fault() {
    let Some(dir) = env::var_os("JIN_HOME_FIXTURE").map(std::path::PathBuf::from) else {
        let dir = TempDir::new();
        let file = dir.path("file");
        fs::write(&file, "not a directory").unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("JIN_HOME_FIXTURE", &dir.0)
            .env("TMPDIR", file).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        assert!(!dir.path("ran").exists());
        return;
    };
    let folder = dir.join("file");
    let error = fs::create_dir(folder.join("probe")).unwrap_err();
    let mut cmd = procio::Cmd::new("/usr/bin/touch");
    cmd.args.push(dir.join("ran").into());
    let run = run_traced(&procio::RunSpec::new(cmd, dir.join("log")), &CleanRun { keep_env: None, scratch_home: true });
    assert_eq!(run.report.no_temp_folder, Some(procio::NoTempFolder {
        folder, kind: error.kind(), message: error.to_string(),
    }));
    assert!(!dir.join("ran").exists());
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
}
