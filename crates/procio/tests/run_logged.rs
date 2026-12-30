// codechi:test zit
//! Zone integration tests for logged runs, outcomes, and process-tree cleanup.
//! These start real throwaway processes, so they are not unit tests.
mod common;

use common::{shell, unix_text, TempDir};
#[cfg(windows)]
use common::batch;
use procio::{run_logged, Cmd, Outcome, RunSpec};
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

fn spec(mut cmd: Cmd, dir: &TempDir) -> RunSpec {
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(if cfg!(windows) { 10 } else { 2 });
    spec.limit = Some(Duration::from_secs(60));
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[cfg(windows)]
fn ticker_run(dir: &TempDir, exit_code: i32) -> Cmd {
    batch(dir, "writer", &[":again", "echo tick>>%1", "ping -n 2 127.0.0.1 >nul", "goto again"]);
    let exit = format!("exit /b {exit_code}");
    batch(dir, "parent", &[
        "start /b cmd /c writer.cmd tick1.txt",
        ":wait1",
        "if not exist tick1.txt (ping -n 2 127.0.0.1 >nul & goto wait1)",
        &exit,
    ])
}

// The idle tree starts no process once running, so its CPU stays under Hung's 1% rule: each sleeper marks its
// start, waits in one ping, and marks its end only if that ping finished.
#[cfg(windows)]
fn idle_tree(dir: &TempDir) -> Cmd {
    batch(dir, "sleeper", &["echo started>%1.start", "ping -n 30 127.0.0.1 >nul", "echo done>%1.done"]);
    batch(dir, "parent", &[
        "start /b cmd /c sleeper.cmd one",
        "start /b cmd /c sleeper.cmd two",
        "ping -n 60 127.0.0.1 >nul",
    ])
}

#[cfg(windows)]
fn assert_ticker_stopped(dir: &TempDir, name: &str) {
    let path = dir.path(name);
    let length = fs::metadata(&path).unwrap().len();
    assert!(length > 0);
    thread::sleep(Duration::from_secs(3));
    assert_eq!(fs::metadata(path).unwrap().len(), length);
}

#[cfg(unix)]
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

#[cfg(unix)]
struct LeftoverGuard(Option<String>);

#[cfg(unix)]
impl Drop for LeftoverGuard {
    fn drop(&mut self) {
        if let Some(pid) = &self.0 {
            let _ = Command::new("kill").args(["-KILL", pid.trim()]).output();
        }
    }
}

#[test]
fn run_logged_records_when_its_root_exit_is_seen() {
    for (name, unix, windows, outcome) in [
        ("success", "exit 0", "exit /b 0", Outcome::Exited { code: 0 }),
        ("failure", "exit 7", "exit /b 7", Outcome::Exited { code: 7 }),
        ("hung", "sleep 60", "ping -n 60 127.0.0.1 >nul", Outcome::Hung),
        ("over limit", "sleep 60", "ping -n 60 127.0.0.1 >nul", Outcome::OverLimit),
    ] {
        let dir = TempDir::new();
        let mut run_spec = spec(shell(unix, windows), &dir);
        if name == "over limit" {
            run_spec.limit = Some(Duration::from_secs(1));
        }
        let before = Instant::now();
        let report = run_logged(&run_spec);
        let after = Instant::now();
        assert_eq!(report.outcome, outcome, "{name}");
        if matches!(outcome, Outcome::Exited { .. }) {
            let seen = report.seen.expect(name);
            assert!((before..=after).contains(&seen), "{name}");
        } else {
            assert_eq!(report.seen, None, "{name}");
        }
        if outcome == Outcome::OverLimit {
            let met = report.limit_met.expect(name);
            assert!((before + Duration::from_secs(1)..=after - report.wall + Duration::from_secs(1)).contains(&met), "{name}");
            assert!(report.wall >= Duration::from_secs(1));
        } else {
            assert_eq!(report.limit_met, None, "{name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn an_exit_first_seen_after_the_own_limit_is_over_limit() {
    let dir = TempDir::new();
    let mut run_spec = spec(shell("sleep 1.5; exit 0", ""), &dir);
    run_spec.limit = Some(Duration::from_secs(1));
    run_spec.tick = Duration::from_secs(3);
    run_spec.hang_window = Duration::from_secs(120);
    let before = Instant::now();
    let report = run_logged(&run_spec);
    let after = Instant::now();
    assert_eq!(report.outcome, Outcome::OverLimit);
    let met = report.limit_met.unwrap();
    assert!((before + Duration::from_secs(1)..=after - report.wall + Duration::from_secs(1)).contains(&met));
    assert!(report.wall >= Duration::from_secs(1));
}

#[cfg(unix)]
#[test]
fn an_exit_first_seen_after_the_own_limit_ends_its_grandchild() {
    let dir = TempDir::new();
    let mut run_spec = spec(shell("sleep 30 & echo $! > pid; sleep 1.5; exit 0", ""), &dir);
    run_spec.limit = Some(Duration::from_secs(1));
    run_spec.tick = Duration::from_secs(3);
    run_spec.hang_window = Duration::from_secs(120);
    let report = run_logged(&run_spec);
    let mut pid = LeftoverGuard(Some(fs::read_to_string(dir.path("pid")).unwrap()));
    assert_eq!(report.outcome, Outcome::OverLimit);
    assert_gone(pid.0.as_deref().unwrap().trim());
    pid.0 = None;
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(unix)]
macro_rules! stop_logged_rows {
    ($(($name:ident, $row:literal)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "stop_requested_logged_helper", "--test-threads=1"])
                .env("PROCIO_STOP_ROW", $row)
                .output().unwrap();
            assert!(output.status.success(), "{}: {} {}", $row,
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("running 1 test"), "{}: helper did not run", $row);
        }
    )*};
}

#[cfg(unix)]
stop_logged_rows!(
    (stop_requested_logged_tree, "tree"),
    (stop_requested_logged_finished, "finished"),
    (stop_requested_logged_first_seen_late, "first_seen_late"),
    (stop_requested_logged_second, "second"),
    (stop_requested_logged_late, "late"),
);

#[cfg(unix)]
#[test]
#[ignore]
fn stop_requested_logged_helper() {
    let row = std::env::var("PROCIO_STOP_ROW").unwrap();
    let dir = TempDir::new();
    if row == "late" {
        let before = procio::runs_ended();
        procio::request_stop();
        let report = run_logged(&spec(shell("touch started", ""), &dir));
        assert_eq!(report.outcome, Outcome::NotLaunched);
        assert_eq!(report.wall, Duration::ZERO);
        assert_eq!(report.cpu, None);
        assert!(!dir.path("started").exists());
        assert_eq!(procio::runs_ended(), before);
        return;
    }
    let command = match row.as_str() {
        "tree" => concat!(
            "trap 'while [ ! -e term ]; do sleep 0.05; done; echo completed; exit 3' TERM; ",
            "sh -c 'trap \"echo term > term\" TERM; echo ready > ready; ",
            "while [ ! -e gate ]; do sleep 0.05; done; echo survived > survived; ",
            "while :; do sleep 1; done' & child=$!; ",
            "while [ ! -e ready ]; do sleep 0.05; done; echo $$ > rootpid; echo $child > pid; wait"
        ),
        "finished" => "trap 'echo completed; exit 3' TERM; echo $$ > pid; while :; do sleep 0.05; done",
        "first_seen_late" => "echo $$ > pid; while [ ! -e gate ]; do sleep 0.05; done; echo completed; exit 7",
        "second" => "trap 'echo term > term; while [ ! -e gate ]; do sleep 0.05; done; echo survived > survived' TERM; echo $$ > pid; while :; do sleep 0.05; done",
        _ => panic!("unexpected row"),
    };
    let mut run_spec = spec(shell(command, ""), &dir);
    run_spec.hang_window = Duration::from_secs(120);
    if row == "first_seen_late" {
        run_spec.tick = Duration::from_secs(10);
    }
    let before = procio::runs_ended();
    let handle = thread::spawn(move || run_logged(&run_spec));
    let deadline = Instant::now() + Duration::from_secs(30);
    let pid = loop {
        if let Ok(pid) = fs::read_to_string(dir.path("pid")) {
            if !pid.trim().is_empty() && (row != "tree" || dir.path("rootpid").exists()) { break pid; }
        }
        assert!(!handle.is_finished());
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(20));
    };
    let mut guard = LeftoverGuard(Some(pid));
    if row == "first_seen_late" {
        thread::sleep(Duration::from_millis(300));
        fs::write(dir.path("gate"), b"").unwrap();
        assert_gone(guard.0.as_deref().unwrap().trim());
        assert!(!handle.is_finished(), "exit was observed before the stop");
    }
    procio::request_stop();
    if row == "tree" {
        assert_gone(fs::read_to_string(dir.path("rootpid")).unwrap().trim());
        thread::sleep(Duration::from_millis(300));
        fs::write(dir.path("gate"), b"").unwrap();
    }
    if row == "second" {
        while !dir.path("term").exists() {
            assert!(!handle.is_finished(), "run ended before handling TERM");
            thread::sleep(Duration::from_millis(20));
        }
        procio::request_stop();
        thread::sleep(Duration::from_secs(1));
        fs::write(dir.path("gate"), b"").unwrap();
    }
    let report = handle.join().unwrap();
    if row == "second" {
        assert!(!dir.path("survived").exists(), "run survived the second stop");
    }
    assert_eq!(report.outcome, Outcome::Told);
    assert!(report.ended_by_jin);
    if row == "finished" || row == "tree" || row == "first_seen_late" {
        assert!(report.seen.is_some(), "{row}: completed exit was not seen");
        assert!(fs::read_to_string(dir.path("output.log")).unwrap().lines().any(|line| line == "completed"));
    }
    if row == "tree" {
        assert_eq!(fs::read_to_string(dir.path("survived")).ok().as_deref(), Some("survived\n"));
    }
    if row != "finished" {
        assert_gone(guard.0.as_deref().unwrap().trim());
    }
    assert_eq!(procio::runs_ended() - before, 1);
    guard.0 = None;
}

#[cfg(unix)]
macro_rules! term_at_signal_rows {
    ($(($name:ident, $row:literal)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "term_at_signal_helper", "--test-threads=1"])
                .env("PROCIO_TERM_ROW", $row)
                .output().unwrap();
            assert!(output.status.success(), "{}: {} {}", $row,
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("running 1 test"), "{}: helper did not run", $row);
        }
    )*};
}

#[cfg(unix)]
term_at_signal_rows!(
    (term_at_signal_told, "told"),
    (term_at_signal_then_limit, "overlap"),
    (term_at_signal_plain_limit, "limit"),
);

#[cfg(unix)]
#[test]
#[ignore]
fn term_at_signal_helper() {
    let row = std::env::var("PROCIO_TERM_ROW").unwrap();
    let dir = TempDir::new();
    let command = concat!(
        "trap ':' TERM; sh -c '",
        "trap \"if [ ! -e term ]; then if [ -e checkpoint ]; then echo late > term; else echo early > term; fi; fi\" TERM; ",
        "echo ready > ready; while [ ! -e gate ]; do sleep 0.05; done; ",
        "echo survived > survived; while :; do sleep 1; done' & child=$!; echo $child > pid; ",
        "while kill -0 $child 2>/dev/null; do wait $child; done"
    );
    let mut run_spec = spec(shell(command, ""), &dir);
    run_spec.hang_window = Duration::from_secs(120);
    run_spec.limit = Some(Duration::from_secs(match row.as_str() {
        "limit" => 1, "overlap" => 4, _ => 60,
    }));
    let root = dir.0.clone();
    let signal_row = row.clone();
    let signal = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !root.join("ready").exists() || !root.join("pid").exists() {
            assert!(Instant::now() < deadline, "child did not become ready");
            thread::sleep(Duration::from_millis(10));
        }
        if signal_row == "overlap" { thread::sleep(Duration::from_millis(3200)); }
        if signal_row != "limit" { procio::request_stop(); }
        thread::sleep(Duration::from_millis(500));
        fs::write(root.join("checkpoint"), b"").unwrap();
        thread::sleep(if signal_row == "overlap" { Duration::from_millis(900) } else { Duration::from_secs(3) });
        fs::write(root.join("gate"), b"").unwrap();
        if signal_row == "overlap" { thread::sleep(Duration::from_secs(1)); }
    });
    let report = run_logged(&run_spec);
    signal.join().unwrap();
    let mut pid = LeftoverGuard(Some(fs::read_to_string(dir.path("pid")).unwrap()));
    assert_eq!(report.outcome, if row == "limit" { Outcome::OverLimit } else { Outcome::Told });
    if row == "limit" {
        assert!(!dir.path("term").exists(), "limit sent TERM");
    } else {
        assert_eq!(fs::read_to_string(dir.path("term")).ok().as_deref(), Some("early\n"));
    }
    assert!(!dir.path("survived").exists(), "child survived the kill boundary");
    assert_gone(pid.0.as_deref().unwrap().trim());
    pid.0 = None;
}

#[test]
fn leftover_after_success_is_stopped() {
    let dir = TempDir::new();
    #[cfg(unix)]
    let cmd = shell("sleep 60 & echo $! > pid; exit 0", "");
    #[cfg(windows)]
    let cmd = ticker_run(&dir, 0);
    let report = run_logged(&spec(cmd, &dir));
    #[cfg(unix)]
    let mut pid = LeftoverGuard(Some(fs::read_to_string(dir.path("pid")).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    #[cfg(unix)]
    {
        assert_gone(pid.0.as_deref().unwrap().trim());
        pid.0 = None;
    }
    // On Windows, a stopped ticker proves the leftover is gone.
    #[cfg(windows)]
    assert_ticker_stopped(&dir, "tick1.txt");
}

#[test]
fn leftover_after_failure_is_stopped_and_exit_code_is_preserved() {
    let dir = TempDir::new();
    #[cfg(unix)]
    let cmd = shell("sleep 60 & echo $! > pid; exit 7", "");
    #[cfg(windows)]
    let cmd = ticker_run(&dir, 7);
    let report = run_logged(&spec(cmd, &dir));
    #[cfg(unix)]
    let mut pid = LeftoverGuard(Some(fs::read_to_string(dir.path("pid")).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 7 });
    #[cfg(unix)]
    {
        assert_gone(pid.0.as_deref().unwrap().trim());
        pid.0 = None;
    }
    // On Windows, a stopped ticker proves the leftover is gone.
    #[cfg(windows)]
    assert_ticker_stopped(&dir, "tick1.txt");
}

#[cfg(unix)]
#[test]
fn leftover_ignoring_term_is_killed() {
    let dir = TempDir::new();
    let cmd = shell("trap '' TERM; sleep 60 & echo $! > pid; exit 0", "");
    let report = run_logged(&spec(cmd, &dir));
    let mut pid = LeftoverGuard(Some(fs::read_to_string(dir.path("pid")).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    assert_gone(pid.0.as_deref().unwrap().trim());
    pid.0 = None;
}

#[test]
fn leftover_cleanup_leaves_unrelated_process_alive() {
    let dir = TempDir::new();
    #[cfg(unix)]
    let mut unrelated = ChildGuard(Command::new("sleep").arg("60").spawn().unwrap());
    #[cfg(windows)]
    let mut unrelated = ChildGuard(
        Command::new("ping").args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap(),
    );
    #[cfg(unix)]
    let cmd = shell("sleep 60 & echo $! > pid; exit 0", "");
    #[cfg(windows)]
    let cmd = ticker_run(&dir, 0);
    let report = run_logged(&spec(cmd, &dir));
    #[cfg(unix)]
    let _pid = LeftoverGuard(Some(fs::read_to_string(dir.path("pid")).unwrap()));
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    // On Windows, a stopped ticker proves the leftover is gone.
    #[cfg(windows)]
    assert_ticker_stopped(&dir, "tick1.txt");
    assert!(matches!(unrelated.0.try_wait(), Ok(None)));
}

#[test]
fn silent_idle_tree_is_hung_and_every_process_is_gone() {
    let dir = TempDir::new();
    #[cfg(unix)]
    let cmd = shell("sleep 60 & echo $! >> pids; sleep 60 & echo $! >> pids; echo $$ >> pids; wait", "");
    #[cfg(windows)]
    let cmd = idle_tree(&dir);
    #[cfg(windows)]
    let started = Instant::now();
    let measured = procio::run_logged_measured(&spec(cmd, &dir));
    assert_eq!(measured.run.outcome, Outcome::Hung);
    let load = measured.other_load.expect("other load should be available");
    assert!((0.0..=1.0).contains(&load), "other load out of range: {load}");
    #[cfg(unix)]
    {
        let recorded = fs::read_to_string(dir.path("pids")).unwrap();
        let pids: Vec<_> = recorded.lines().collect();
        assert_eq!(pids.len(), 3);
        for pid in pids {
            assert_gone(pid);
        }
    }
    #[cfg(windows)]
    {
        thread::sleep(Duration::from_secs(35).saturating_sub(started.elapsed()));
        for name in ["one", "two"] {
            assert!(dir.path(&format!("{name}.start")).exists(), "sleeper {name} never started");
            assert!(!dir.path(&format!("{name}.done")).exists(), "sleeper {name} outlived the run");
        }
    }
}

#[test]
fn missing_program_and_missing_path_are_not_installed() {
    let dir = TempDir::new();
    let unique = dir.0.file_name().unwrap().to_str().unwrap();
    for program in [
        format!("jin-no-such-program-{unique}"),
        dir.path("nonexistent-dir").join("tool").to_string_lossy().into_owned(),
    ] {
        assert_eq!(run_logged(&spec(Cmd::new(&program), &dir)).outcome, Outcome::NotInstalled);
    }
}

// Windows has no external Unix signals and terminates the job instead.
#[cfg(unix)]
#[test]
fn external_signal_is_distinct_from_exit_code() {
    let dir = TempDir::new();
    let pidfile = dir.path("pid");
    let cmd = shell("echo $$ > pid; exec sleep 60", "");
    let mut run_spec = spec(cmd, &dir);
    // The run is silent by design; a loaded machine can delay the kill below, so the window is wide enough that the
    // kill, sent as soon as the pid file appears, lands before the run could be called Hung.
    run_spec.hang_window = Duration::from_secs(5);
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
    assert_eq!(run_logged(&spec(shell("exit 15", "exit 15"), &dir)).outcome, Outcome::Exited { code: 15 });
}

#[test]
fn exit_codes_pass_through() {
    let dir = TempDir::new();
    assert_eq!(run_logged(&spec(shell("exit 3", "exit 3"), &dir)).outcome, Outcome::Exited { code: 3 });
    assert_eq!(run_logged(&spec(shell("true", "exit 0"), &dir)).outcome, Outcome::Exited { code: 0 });
}

#[test]
fn stdout_and_stderr_are_written_to_the_log() {
    let dir = TempDir::new();
    let cmd = shell("echo out-line; echo err-line >&2", "echo out-line& (echo err-line)1>&2");
    assert_eq!(run_logged(&spec(cmd, &dir)).outcome, Outcome::Exited { code: 0 });
    let log = fs::read_to_string(dir.path("output.log")).unwrap();
    assert!(log.lines().any(|line| line == "out-line"), "{log}");
    assert!(log.lines().any(|line| line == "err-line"), "{log}");
}

#[test]
fn running_process_emits_alive_line_on_stderr() {
    if std::env::var_os("JIN_ALIVE_CHILD").is_some() {
        let dir = TempDir::new();
        let mut run_spec = spec(shell("sleep 1", "ping -n 2 127.0.0.1 >nul"), &dir);
        run_spec.alive_every = Some(Duration::from_millis(200));
        // The run is silent for its whole second; on unix a loaded machine can stretch that, so the window is 5 s,
        // wider than spec()'s 2 s. Windows keeps 10 s.
        run_spec.hang_window = Duration::from_secs(if cfg!(windows) { 10 } else { 5 });
        assert_eq!(run_logged(&run_spec).outcome, Outcome::Exited { code: 0 });
        return;
    }

    let output = Command::new(std::env::current_exe().unwrap())
        .args(["running_process_emits_alive_line_on_stderr", "--exact", "--nocapture"])
        .env("JIN_ALIVE_CHILD", "1")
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

    if let Some(enabled) = std::env::var_os("JIN_PASSTHROUGH_CHILD") {
        let dir = TempDir::new();
        let gate = PathBuf::from(std::env::var_os("JIN_PASSTHROUGH_GATE").unwrap());
        #[cfg(unix)]
        let mut cmd = shell(
            concat!(
                "printf 'procio-live-a91-stdout-before\\n'; ",
                "printf 'procio-live-b82-stderr-before\\n' >&2; ",
                "while [ ! -e \"$1\" ]; do sleep 0.05; done; ",
                "printf 'procio-live-c73-stdout-after\\n'; ",
                "printf 'procio-live-d64-stderr-final\\n' >&2; exit 0"
            ),
            "",
        );
        #[cfg(unix)]
        cmd.args.push("sh".into());
        #[cfg(windows)]
        let mut cmd = batch(&dir, "passthrough", &[
            "echo procio-live-a91-stdout-before",
            "(echo procio-live-b82-stderr-before)1>&2",
            ":wait",
            "if not exist %1 (ping -n 1 -w 50 127.0.0.1 >nul & goto wait)",
            "echo procio-live-c73-stdout-after",
            "(echo procio-live-d64-stderr-final)1>&2",
            "exit /b 0",
        ]);
        cmd.args.push(gate.into_os_string());
        let mut run_spec = spec(cmd, &dir);
        run_spec.hang_window = Duration::from_secs(45);
        run_spec.pass_through = enabled == "on";
        assert_eq!(
            run_logged(&run_spec).outcome,
            Outcome::Exited { code: 0 },
            "child did not exit normally"
        );
        fs::copy(dir.path("output.log"), std::env::var_os("JIN_PASSTHROUGH_LOG").unwrap()).unwrap();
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
                .env("JIN_PASSTHROUGH_CHILD", enabled)
                .env("JIN_PASSTHROUGH_LOG", &log_path)
                .env("JIN_PASSTHROUGH_GATE", &gate)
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
                if unix_text(&String::from_utf8_lossy(&line)) == "procio-live-a91-stdout-before\n" {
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
            unix_text(&String::from_utf8_lossy(&log)),
            concat!(
                "procio-live-a91-stdout-before\n",
                "procio-live-b82-stderr-before\n",
                "procio-live-c73-stdout-after\n",
                "procio-live-d64-stderr-final\n"
            ),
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
    #[cfg(unix)]
    let cmd = shell("while :; do :; done", "");
    #[cfg(windows)]
    let cmd = batch(&dir, "busy", &[":loop", "goto loop"]);
    let mut run_spec = spec(cmd, &dir);
    // A loaded machine can starve a spinning shell for a second or more, so the window is 5 s, wider than spec()'s
    // 2 s. The limit is twice the window, so the watch has several reads past a full window in which it could call
    // the run Hung; that keeps the test from being vacuous on every platform, Windows included, where spec()'s
    // window is 10 s.
    run_spec.hang_window = Duration::from_secs(5);
    run_spec.limit = Some(Duration::from_secs(10));
    let report = run_logged(&run_spec);
    assert_eq!(report.outcome, Outcome::OverLimit);
    assert!(report.cpu.unwrap() > Duration::ZERO);
    assert!(report.wall >= Duration::from_secs(10));
}

#[cfg(unix)]
#[test]
fn term_ignoring_process_tree_is_killed_at_limit() {
    let dir = TempDir::new();
    let cmd = shell("trap '' TERM; sleep 60 & echo $$ > pid; echo $! >> pid; wait", "");
    let mut run_spec = spec(cmd, &dir);
    run_spec.limit = Some(Duration::from_secs(1));
    run_spec.hang_window = Duration::from_secs(600);
    assert_eq!(run_logged(&run_spec).outcome, Outcome::OverLimit);
    let recorded = fs::read_to_string(dir.path("pid")).unwrap();
    assert_eq!(recorded.lines().count(), 2, "expected the shell and its child");
    for pid in recorded.lines() {
        assert_gone(pid);
    }
}

#[test]
fn noisy_idle_process_exits_instead_of_being_hung() {
    let dir = TempDir::new();
    let cmd = shell(
        "i=0; while [ $i -lt 16 ]; do echo tick; sleep 0.5; i=$((i+1)); done",
        "ping -n 30 127.0.0.1",
    );
    let mut run_spec = spec(cmd, &dir);
    // On unix a loaded machine can starve the writer for a second or more, so the window is 5 s, wider than spec()'s
    // 2 s; the unix writer runs about 8 s, so the run would be Hung if its output did not count. On Windows the writer
    // is one ping process printing a reply about once a second, so the tree's CPU stays under Hung's 1% rule and only
    // its output growth keeps the run from Hung; it runs about 29 s against the 10 s window.
    run_spec.hang_window = Duration::from_secs(if cfg!(windows) { 10 } else { 5 });
    assert_eq!(run_logged(&run_spec).outcome, Outcome::Exited { code: 0 });
}
