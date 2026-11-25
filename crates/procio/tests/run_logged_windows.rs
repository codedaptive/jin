#![cfg(windows)]

use procio::{run_clean, run_logged, CleanRun, Cmd, Outcome, RunSpec};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

fn spec(mut cmd: Cmd, dir: &TempDir) -> RunSpec {
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(600);
    spec.limit = Some(Duration::from_secs(60));
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

fn shell(script: &str) -> Cmd {
    Cmd { args: vec!["/c".into(), script.into()], ..Cmd::new("cmd") }
}

#[test]
fn stdout_alone_reaches_the_log_with_stderr_noise() {
    let dir = TempDir::new();
    let mut run_spec = spec(shell("echo noise 1>&2 & echo 1.2.3"), &dir);
    run_spec.stderr_log = Some(dir.path("stderr.log"));
    let report = run_clean(&run_spec, &CleanRun::default());
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    let log = fs::read_to_string(dir.path("output.log")).unwrap();
    assert_eq!(log.lines().next().unwrap().trim_end_matches('\r'), "1.2.3");
    assert!(fs::read_to_string(dir.path("stderr.log")).unwrap().contains("noise"));
}

#[test]
fn exit_code_passes_through() {
    let dir = TempDir::new();
    assert_eq!(run_logged(&spec(shell("exit 3"), &dir)).outcome, Outcome::Exited { code: 3 });
}

#[test]
fn missing_program_is_not_installed() {
    let dir = TempDir::new();
    let program = format!("tensile-no-such-program-{}", dir.0.file_name().unwrap().to_str().unwrap());
    assert_eq!(run_logged(&spec(Cmd::new(&program), &dir)).outcome, Outcome::NotInstalled);
}

#[test]
fn over_limit_stops_the_run() {
    let dir = TempDir::new();
    let mut run_spec = spec(shell("ping -n 60 127.0.0.1"), &dir);
    run_spec.limit = Some(Duration::from_secs(1));
    assert_eq!(run_logged(&run_spec).outcome, Outcome::OverLimit);
    let length = fs::metadata(dir.path("output.log")).unwrap().len();
    // Give a surviving ping longer than its one-second interval to write, not a speed check.
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(fs::metadata(dir.path("output.log")).unwrap().len(), length);
}

#[test]
fn scratch_home_is_fresh_and_removed() {
    let dir = TempDir::new();
    let clean = CleanRun {
        keep_env: Some(vec!["PATH".into(), "SYSTEMROOT".into(), "COMSPEC".into(), "PATHEXT".into()]),
        scratch_home: true,
    };
    let report = run_clean(&spec(shell("echo %USERPROFILE%"), &dir), &clean);
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    let log = fs::read_to_string(dir.path("output.log")).unwrap();
    let home = Path::new(log.lines().next().unwrap());
    assert!(home.is_absolute());
    assert_ne!(Some(home.as_os_str()), std::env::var_os("USERPROFILE").as_deref());
    assert!(!home.exists(), "{}", home.display());
}
