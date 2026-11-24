//! Zone integration tests for logged runs, outcomes, and process-tree cleanup.
//! These start real throwaway processes, so they are not unit tests.
#![cfg(unix)]

use procio::{run_logged, Cmd, Outcome, RunSpec};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let name = format!(
            "tensile-procio-{}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn spec(cmd: Cmd, dir: &TempDir) -> RunSpec {
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(2);
    spec.limit = Some(Duration::from_secs(60));
    spec.kill_grace = Duration::from_secs(1);
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

fn shell(script: &str, path: Option<&Path>) -> Cmd {
    let mut args = vec!["-c".to_owned(), script.to_owned()];
    if let Some(path) = path {
        args.push("sh".to_owned());
        args.push(path.to_str().unwrap().to_owned());
    }
    Cmd { args: args.into_iter().map(Into::into).collect(), ..Cmd::new("sh") }
}

fn assert_gone(pid: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", pid])
            .output()
            .unwrap();
        let state = String::from_utf8(output.stdout).unwrap();
        if state.trim().is_empty() || state.trim_start().starts_with('Z') {
            return;
        }
        assert!(Instant::now() < deadline, "process {pid} still exists: {state}");
        thread::sleep(Duration::from_millis(100));
    }
}

struct LeftoverGuard(Option<String>);

impl Drop for LeftoverGuard {
    fn drop(&mut self) {
        if let Some(pid) = &self.0 {
            let _ = Command::new("kill").args(["-KILL", pid.trim()]).output();
        }
    }
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn leftover_after_success_is_stopped() {
    let dir = TempDir::new();
    let pidfile = dir.path("pid");
    let cmd = shell("sleep 60 & echo $! > \"$1\"; exit 0", Some(&pidfile));
    let report = run_logged(&spec(cmd, &dir));
    let mut pid = LeftoverGuard(Some(fs::read_to_string(pidfile).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    assert_gone(pid.0.as_deref().unwrap().trim());
    pid.0 = None;
}

#[test]
fn leftover_after_failure_is_stopped_and_exit_code_is_preserved() {
    let dir = TempDir::new();
    let pidfile = dir.path("pid");
    let cmd = shell("sleep 60 & echo $! > \"$1\"; exit 7", Some(&pidfile));
    let report = run_logged(&spec(cmd, &dir));
    let mut pid = LeftoverGuard(Some(fs::read_to_string(pidfile).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 7 });
    assert_gone(pid.0.as_deref().unwrap().trim());
    pid.0 = None;
}

#[test]
fn leftover_ignoring_term_is_killed_after_grace() {
    let dir = TempDir::new();
    let pidfile = dir.path("pid");
    let cmd = shell(
        "(trap \"\" TERM; while :; do sleep 1; done) & echo $! > \"$1\"; exit 0",
        Some(&pidfile),
    );
    let mut run_spec = spec(cmd, &dir);
    run_spec.kill_grace = Duration::from_secs(1);
    let report = run_logged(&run_spec);
    let mut pid = LeftoverGuard(Some(fs::read_to_string(pidfile).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    assert_gone(pid.0.as_deref().unwrap().trim());
    pid.0 = None;
    assert!(report.wall >= Duration::from_secs(1));
}

#[test]
fn leftover_cleanup_leaves_unrelated_process_alive() {
    let dir = TempDir::new();
    let unrelated = ChildGuard(Command::new("sleep").arg("60").spawn().unwrap());
    let pidfile = dir.path("pid");
    let cmd = shell("sleep 60 & echo $! > \"$1\"; exit 0", Some(&pidfile));
    let report = run_logged(&spec(cmd, &dir));
    let _pid = LeftoverGuard(Some(fs::read_to_string(pidfile).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    let state = Command::new("ps")
        .args(["-o", "stat=", "-p", &unrelated.0.id().to_string()])
        .output()
        .unwrap();
    let state = String::from_utf8(state.stdout).unwrap();
    assert!(!state.trim().is_empty() && !state.trim_start().starts_with('Z'), "{state}");
}

#[test]
fn silent_idle_tree_is_hung_and_every_process_is_gone() {
    let dir = TempDir::new();
    let pids = dir.path("pids");
    let cmd = shell(
        "sleep 60 & echo $! >> \"$1\"; sleep 60 & echo $! >> \"$1\"; echo $$ >> \"$1\"; wait",
        Some(&pids),
    );
    let report = run_logged(&spec(cmd, &dir));
    assert_eq!(report.outcome, Outcome::Hung);
    let recorded = fs::read_to_string(pids).unwrap();
    let pids: Vec<_> = recorded.lines().collect();
    assert_eq!(pids.len(), 3);
    for pid in pids {
        assert_gone(pid);
    }
}

#[test]
fn missing_program_and_missing_path_are_not_installed() {
    let dir = TempDir::new();
    let unique = dir.0.file_name().unwrap().to_str().unwrap();
    for program in [
        format!("tensile-no-such-program-{unique}"),
        format!("/nonexistent-dir-{unique}/tool"),
    ] {
        assert_eq!(run_logged(&spec(Cmd::new(&program), &dir)).outcome, Outcome::NotInstalled);
    }
}

#[test]
fn external_signal_is_distinct_from_exit_code() {
    let dir = TempDir::new();
    let pidfile = dir.path("pid");
    let cmd = shell("echo $$ > \"$1\"; exec sleep 60", Some(&pidfile));
    let run_spec = spec(cmd, &dir);
    let handle = thread::spawn(move || run_logged(&run_spec));
    let deadline = Instant::now() + Duration::from_secs(60);
    let pid = loop {
        if let Ok(contents) = fs::read_to_string(&pidfile) {
            if !contents.trim().is_empty() {
                break contents;
            }
        }
        assert!(!handle.is_finished(), "run ended before writing its pid");
        assert!(Instant::now() < deadline, "run did not write its pid");
        thread::sleep(Duration::from_millis(50));
    };
    assert!(Command::new("kill").args(["-TERM", pid.trim()]).status().unwrap().success());
    assert_eq!(handle.join().unwrap().outcome, Outcome::KilledByOther { signal: 15 });
    assert_eq!(run_logged(&spec(shell("exit 15", None), &dir)).outcome, Outcome::Exited { code: 15 });
}

#[test]
fn exit_codes_pass_through() {
    let dir = TempDir::new();
    assert_eq!(run_logged(&spec(shell("exit 3", None), &dir)).outcome, Outcome::Exited { code: 3 });
    assert_eq!(run_logged(&spec(Cmd::new("true"), &dir)).outcome, Outcome::Exited { code: 0 });
}

#[test]
fn stdout_and_stderr_are_written_to_the_log() {
    let dir = TempDir::new();
    let cmd = shell("echo out-line; echo err-line >&2", None);
    assert_eq!(run_logged(&spec(cmd, &dir)).outcome, Outcome::Exited { code: 0 });
    let log = fs::read_to_string(dir.path("output.log")).unwrap();
    assert!(log.lines().any(|line| line == "out-line"), "{log}");
    assert!(log.lines().any(|line| line == "err-line"), "{log}");
}

#[test]
fn running_process_emits_alive_line_on_stderr() {
    if std::env::var_os("TENSILE_ALIVE_CHILD").is_some() {
        let dir = TempDir::new();
        let mut run_spec = spec(shell("sleep 1", None), &dir);
        run_spec.alive_every = Some(Duration::from_millis(200));
        assert_eq!(run_logged(&run_spec).outcome, Outcome::Exited { code: 0 });
        return;
    }

    let output = Command::new(std::env::current_exe().unwrap())
        .args(["running_process_emits_alive_line_on_stderr", "--exact", "--nocapture"])
        .env("TENSILE_ALIVE_CHILD", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "child test failed: {stderr}");
    assert!(
        stderr.lines().any(|line| line.contains("still running") && line.contains("bytes of output")),
        "missing alive line in stderr: {stderr}"
    );
}

#[test]
fn logged_output_passes_through_to_stderr_when_enabled() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    use std::sync::mpsc;

    if let Some(enabled) = std::env::var_os("TENSILE_PASSTHROUGH_CHILD") {
        let dir = TempDir::new();
        let gate = PathBuf::from(std::env::var_os("TENSILE_PASSTHROUGH_GATE").unwrap());
        let mut cmd = shell(
            concat!(
                "printf 'procio-live-a91-stdout-before\\n'; ",
                "printf 'procio-live-b82-stderr-before\\n' >&2; ",
                "while [ ! -e \"$1\" ]; do sleep 0.05; done; ",
                "printf 'procio-live-c73-stdout-after\\n'; ",
                "printf 'procio-live-d64-stderr-final\\n' >&2; exit 0"
            ),
            Some(&gate),
        );
        cmd.cwd = Some(dir.0.clone());
        let mut run_spec = spec(cmd, &dir);
        run_spec.hang_window = Duration::from_secs(45);
        run_spec.pass_through = enabled == "on";
        assert_eq!(
            run_logged(&run_spec).outcome,
            Outcome::Exited { code: 0 },
            "child did not exit normally"
        );
        fs::copy(dir.path("output.log"), std::env::var_os("TENSILE_PASSTHROUGH_LOG").unwrap()).unwrap();
        return;
    }

    let dir = TempDir::new();
    for enabled in ["on", "off"] {
        let log_path = dir.path(&format!("{enabled}.log"));
        let gate = dir.path(&format!("{enabled}.gate"));
        if enabled == "off" {
            fs::write(&gate, b"").unwrap();
        }
        let mut child = ChildGuard(
            Command::new(std::env::current_exe().unwrap())
                .args(["logged_output_passes_through_to_stderr_when_enabled", "--exact", "--nocapture"])
                .env("TENSILE_PASSTHROUGH_CHILD", enabled)
                .env("TENSILE_PASSTHROUGH_LOG", &log_path)
                .env("TENSILE_PASSTHROUGH_GATE", &gate)
                .current_dir(&dir.0)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let (sender, receiver) = mpsc::channel();
        let stderr = child.0.stderr.take().unwrap();
        let reader = thread::spawn(move || {
            let mut reader = BufReader::new(stderr);
            let mut output = Vec::new();
            let mut line = Vec::new();
            while reader.read_until(b'\n', &mut line).unwrap() != 0 {
                if line == b"procio-live-a91-stdout-before\n" {
                    let _ = sender.send(());
                }
                output.extend_from_slice(&line);
                line.clear();
            }
            output
        });
        let early = enabled == "off" || receiver.recv_timeout(Duration::from_secs(30)).is_ok();
        fs::write(&gate, b"").unwrap();
        let stderr = reader.join().unwrap();
        let status = child.0.wait().unwrap();
        assert!(
            early,
            "early line did not reach stderr while the run was going: {}",
            String::from_utf8_lossy(&stderr)
        );
        assert!(status.success(), "{enabled}: child failed: {}", String::from_utf8_lossy(&stderr));
        let log = fs::read(log_path).unwrap();
        assert_eq!(
            log.as_slice(),
            concat!(
                "procio-live-a91-stdout-before\n",
                "procio-live-b82-stderr-before\n",
                "procio-live-c73-stdout-after\n",
                "procio-live-d64-stderr-final\n"
            )
            .as_bytes(),
            "{enabled}: incomplete or changed log"
        );
        if enabled == "on" {
            assert_eq!(stderr, log, "stderr differs from log: {}", String::from_utf8_lossy(&stderr));
        } else {
            assert!(stderr.is_empty(), "pass-through disabled: {}", String::from_utf8_lossy(&stderr));
        }
    }
}

#[test]
fn silent_busy_process_is_over_limit_not_hung_and_reports_cpu() {
    let dir = TempDir::new();
    let mut run_spec = spec(shell("while :; do :; done", None), &dir);
    run_spec.limit = Some(Duration::from_secs(4));
    let report = run_logged(&run_spec);
    assert_eq!(report.outcome, Outcome::OverLimit);
    assert!(report.cpu.unwrap() > Duration::ZERO);
    assert!(report.wall >= Duration::from_secs(4));
}

#[test]
fn term_ignoring_process_is_killed_after_grace() {
    let dir = TempDir::new();
    let pidfile = dir.path("pid");
    let cmd = shell(
        "trap '' TERM; echo $$ > \"$1\"; while :; do sleep 1 & echo $! >> \"$1\"; wait $!; done",
        Some(&pidfile),
    );
    let mut run_spec = spec(cmd, &dir);
    run_spec.limit = Some(Duration::from_secs(1));
    run_spec.hang_window = Duration::from_secs(600);
    assert_eq!(run_logged(&run_spec).outcome, Outcome::OverLimit);
    let recorded = fs::read_to_string(pidfile).unwrap();
    let pids: Vec<_> = recorded.lines().collect();
    assert!(pids.len() >= 2, "expected the shell and at least one child");
    for pid in pids {
        assert_gone(pid);
    }
}

#[test]
fn noisy_idle_process_exits_instead_of_being_hung() {
    let dir = TempDir::new();
    let cmd = shell("for i in 1 2 3 4 5 6; do echo tick; sleep 0.5; done", None);
    assert_eq!(run_logged(&spec(cmd, &dir)).outcome, Outcome::Exited { code: 0 });
}
