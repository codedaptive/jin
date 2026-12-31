// codechi:test zit
#![cfg(target_os = "linux")]

mod common;
#[path = "common/stop_trace.rs"]
mod stop_trace;

use common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, RunSpec, UnseenWhy};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn spec(mut cmd: Cmd, dir: &Path, log: &str) -> RunSpec {
    cmd.cwd = Some(dir.to_path_buf());
    let mut spec = RunSpec::new(cmd, dir.join(log));
    spec.hang_window = Duration::from_secs(600);
    spec.limit = Some(Duration::from_secs(60));
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

fn shell(script: &str) -> Cmd {
    let mut cmd = Cmd::new("/bin/sh");
    cmd.args = vec!["-c".into(), script.into()];
    cmd
}

#[test]
fn traced_exit_first_seen_after_the_own_limit_is_over_limit() {
    let dir = TempDir::new();
    let root = dir.canonical();
    let mut run_spec = spec(shell("sleep 1.5; exit 0"), &root, "output.log");
    run_spec.limit = Some(Duration::from_secs(1));
    run_spec.tick = Duration::from_secs(3);
    run_spec.hang_window = Duration::from_secs(120);
    assert_eq!(run_traced(&run_spec, &CleanRun::default()).report.outcome, Outcome::OverLimit);
}

macro_rules! traced_term_at_signal_rows {
    ($(($name:ident, $row:literal)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "traced_term_at_signal_helper", "--test-threads=1"])
                .env("PROCIO_TRACED_TERM_ROW", $row)
                .output().unwrap();
            assert!(output.status.success(), "{}: {} {}", $row,
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("running 1 test"), "{}: helper did not run", $row);
        }
    )*};
}

traced_term_at_signal_rows!(
    (traced_term_at_signal_told, "told"),
    (traced_term_at_signal_numeric_exit, "numeric_exit"),
    (traced_term_at_signal_then_limit, "overlap"),
    (traced_term_at_signal_plain_limit, "limit"),
);

#[test]
#[ignore]
fn traced_term_at_signal_helper() {
    let row = std::env::var("PROCIO_TRACED_TERM_ROW").unwrap();
    let dir = TempDir::new();
    let root = fs::canonicalize(&dir.0).unwrap();
    let command = if row == "numeric_exit" {
        "trap 'echo completed; exit 7' TERM; echo $$ > pid; echo ready > ready; while :; do sleep 0.05; done"
    } else { concat!(
        "trap ':' TERM; sh -c '",
        "trap \"if [ ! -e term ]; then if [ -e checkpoint ]; then echo late > term; else echo early > term; fi; fi\" TERM; ",
        "echo ready > ready; while [ ! -e gate ]; do sleep 0.05; done; ",
        "echo survived > survived; while :; do sleep 1; done' & child=$!; echo $child > pid; ",
        "while kill -0 $child 2>/dev/null; do wait $child; done"
    ) };
    let mut run_spec = spec(shell(command), &root, "output.log");
    run_spec.limit = Some(Duration::from_secs(match row.as_str() {
        "limit" => 1, "overlap" => 4, _ => 60,
    }));
    let signal_root = root.clone();
    let signal_row = row.clone();
    let signal = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while !signal_root.join("ready").exists() || !signal_root.join("pid").exists() {
            assert!(std::time::Instant::now() < deadline, "child did not become ready");
            std::thread::sleep(Duration::from_millis(10));
        }
        if signal_row == "overlap" { std::thread::sleep(Duration::from_millis(3200)); }
        if signal_row != "limit" { procio::request_stop(); }
        if signal_row == "numeric_exit" { return; }
        std::thread::sleep(Duration::from_millis(500));
        fs::write(signal_root.join("checkpoint"), b"").unwrap();
        std::thread::sleep(if signal_row == "overlap" { Duration::from_millis(900) } else { Duration::from_secs(3) });
        fs::write(signal_root.join("gate"), b"").unwrap();
        if signal_row == "overlap" { std::thread::sleep(Duration::from_secs(1)); }
    });
    let traced = run_traced(&run_spec, &CleanRun::default());
    signal.join().unwrap();
    assert!(!traced.processes.is_empty(), "ptrace did not trace the run");
    assert_eq!(traced.report.outcome, if row == "limit" { Outcome::OverLimit } else { Outcome::Told });
    if row == "numeric_exit" {
        assert!(traced.report.ended_by_jin);
        assert!(traced.report.seen.is_some());
        assert!(fs::read_to_string(root.join("output.log")).unwrap().lines().any(|line| line == "completed"));
    } else if row == "limit" {
        assert!(!root.join("term").exists(), "limit sent TERM");
    } else {
        assert_eq!(fs::read_to_string(root.join("term")).ok().as_deref(), Some("early\n"));
    }
    assert!(!root.join("survived").exists(), "child survived the kill boundary");
}

#[test]
#[ignore]
fn mutation_helper() {
    if std::env::var_os("PROCIO_EXCHANGE").is_some() {
        let from = std::ffi::CString::new("from").unwrap();
        let to = std::ffi::CString::new("to").unwrap();
        assert_eq!(unsafe { libc::renameat2(libc::AT_FDCWD, from.as_ptr(), libc::AT_FDCWD, to.as_ptr(), 2) }, 0);
        return;
    }
    fs::remove_file("removed").unwrap();
    fs::remove_dir("removed-dir").unwrap();
    fs::rename("from", "to").unwrap();
    assert!(fs::remove_file("missing").is_err());
    assert!(fs::rename("missing-from", "missing-to").is_err());
}

#[test]
fn traced_run_records_removes_and_renames() {
    let dir = TempDir::new();
    let root = dir.canonical();
    for name in ["removed", "from"] { fs::write(root.join(name), b"data").unwrap(); }
    fs::create_dir(root.join("removed-dir")).unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "mutation_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    let traced = run_traced(&spec(cmd, &root, "output.log"), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.is_empty(), "{:?}", traced.unseen);
    let removed: BTreeSet<_> = [root.join("removed"), root.join("removed-dir")].into();
    assert_eq!(traced.removed, removed);
    assert_eq!(traced.renamed, [(root.join("to"), root.join("from"))].into());
    assert!(traced.processes.values().any(|p| p.removed == removed));
    assert!(traced.processes.values().any(|p| p.renamed.get(&root.join("to")) == Some(&root.join("from"))));
    for path in [root.join("removed"), root.join("removed-dir"), root.join("from"), root.join("to")] {
        assert!(!traced.read.contains(&path));
        assert!(!traced.kinds.contains_key(&path));
    }
}

#[test]
fn traced_renameat2_exchange() {
    let dir = TempDir::new();
    let root = dir.canonical();
    fs::write(root.join("from"), b"first").unwrap();
    fs::write(root.join("to"), b"second").unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "mutation_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("PROCIO_EXCHANGE".into(), "1".into()));
    let traced = run_traced(&spec(cmd, &root, "output.log"), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.is_empty(), "{:?}", traced.unseen);
    let renamed = [(root.join("to"), root.join("from")), (root.join("from"), root.join("to"))].into();
    let removed: BTreeSet<_> = [].into();
    assert_eq!(traced.removed, removed);
    assert_eq!(traced.renamed, renamed);
    assert!(traced.processes.values().any(|p| p.removed == removed && p.renamed == renamed));
}

#[test]
fn failed_creating_open_keeps_unresolved_read() {
    let dir = TempDir::new();
    let root = dir.canonical();
    std::os::unix::fs::symlink("loop", root.join("loop")).unwrap();
    let path = root.join("loop/file");
    let created = root.join("created");
    let existing = root.join("existing");
    fs::write(&existing, "before").unwrap();
    let traced = run_traced(&spec(shell(": > created; : > existing; : > loop/file"), &root, "output.log"), &CleanRun::default());
    assert!(matches!(traced.report.outcome, Outcome::Exited { code } if code != 0));
    assert_eq!(traced.kinds.get(&created), Some(&procio::ReadKind::Create));
    assert_eq!(traced.kinds.get(&existing), Some(&procio::ReadKind::Write));
    assert!(traced.unresolved.contains(&path));
    assert_eq!(traced.kinds.get(&path), Some(&procio::ReadKind::Open));
    assert!(traced.processes.values().any(|process| {
        process.unresolved.contains(&path) && process.paths.get(&path) == Some(&procio::ReadKind::Open)
    }));
}

#[test]
fn traces_reads_from_the_whole_process_tree() {
    let dir = TempDir::new();
    let root = dir.canonical();
    for name in ["a", "b", "c"] {
        fs::write(root.join(name), name).unwrap();
    }
    let cmd = shell("cat a >/dev/null; cat b >/dev/null; /bin/sh -c \"cat c >/dev/null\"");
    let traced = run_traced(&spec(cmd, &root, "output.log"), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.is_empty(), "{:?}", traced.unseen);
    let inside: BTreeSet<_> = traced.read.into_iter().filter(|path| path != &root && path.starts_with(&root)).collect();
    let expected: BTreeSet<_> = ["a", "b", "c"].into_iter().map(|name| root.join(name)).collect();
    assert_eq!(inside, expected);
}

#[test]
fn forbidden_inner_run() {
    let Some(root) = std::env::var_os("JIN_TRACE_FORBIDDEN_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let traced = run_traced(
        &spec(shell("cat a >/dev/null"), &root, "inner.log"),
        &CleanRun::default(),
    );
    let forbidden = matches!(traced.unseen.as_slice(), [entry]
        if entry.program == Path::new("/bin/sh") && matches!(entry.why, UnseenWhy::TraceForbidden));
    fs::write(
        root.join("inner-result"),
        format!("{forbidden}\n{}\n{:?}\n", traced.read.is_empty(), traced.report.outcome),
    )
    .unwrap();
}

#[test]
fn forbidden_trace_reports_the_program_and_runs_untraced() {
    let dir = TempDir::new();
    let root = dir.canonical();
    fs::write(root.join("a"), "a").unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "forbidden_inner_run", "--nocapture", "--test-threads=1"]
        .into_iter()
        .map(Into::into)
        .collect();
    cmd.env.push(("JIN_TRACE_FORBIDDEN_ROOT".into(), root.clone().into_os_string()));
    let traced = run_traced(&spec(cmd, &root, "outer.log"), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.is_empty(), "{:?}", traced.unseen);
    let result = fs::read_to_string(root.join("inner-result")).unwrap();
    assert_eq!(result.lines().collect::<Vec<_>>(), ["true", "true", "Exited { code: 0 }"]);
}

#[test]
fn traced_run_still_enforces_the_limit() {
    let dir = TempDir::new();
    let root = dir.canonical();
    let mut run_spec = spec(shell("sleep 30"), &root, "output.log");
    run_spec.limit = Some(Duration::from_secs(1));
    let traced = run_traced(&run_spec, &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::OverLimit);
}
