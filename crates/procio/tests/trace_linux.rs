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
    spec.kill_grace = Duration::from_millis(200);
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
    let root = fs::canonicalize(&dir.0).unwrap();
    let mut run_spec = spec(shell("sleep 1.5; exit 0"), &root, "output.log");
    run_spec.limit = Some(Duration::from_secs(1));
    run_spec.tick = Duration::from_secs(3);
    run_spec.hang_window = Duration::from_secs(120);
    assert_eq!(run_traced(&run_spec, &CleanRun::default()).report.outcome, Outcome::OverLimit);
}

#[test]
fn traces_reads_from_the_whole_process_tree() {
    let dir = TempDir::new();
    let root = fs::canonicalize(&dir.0).unwrap();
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
    let root = fs::canonicalize(&dir.0).unwrap();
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
    let root = fs::canonicalize(&dir.0).unwrap();
    let mut run_spec = spec(shell("sleep 30"), &root, "output.log");
    run_spec.limit = Some(Duration::from_secs(1));
    let traced = run_traced(&run_spec, &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::OverLimit);
}
