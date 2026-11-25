#![cfg(unix)]

use procio::{run_clean, CleanRun, Cmd, Outcome, RunSpec};
use std::fs;
use std::path::PathBuf;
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

fn spec(script: &str, dir: &TempDir) -> RunSpec {
    let mut cmd = Cmd { args: vec!["-c".into(), script.into()], ..Cmd::new("sh") };
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.stderr_log = Some(dir.path("stderr.log"));
    spec.hang_window = Duration::from_secs(1);
    spec.limit = None;
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[test]
fn stdout_alone_reaches_the_log_with_stderr_noise() {
    let dir = TempDir::new();
    let run_spec = spec("echo noise >&2; echo 1.2.3", &dir);
    let report = run_clean(&run_spec, &CleanRun::default());
    assert_eq!(report.outcome, Outcome::Exited { code: 0 });
    assert_eq!(fs::read_to_string(dir.path("output.log")).unwrap(), "1.2.3\n");
    assert_eq!(fs::read_to_string(dir.path("stderr.log")).unwrap(), "noise\n");
}

#[test]
fn stderr_only_writer_is_not_hung() {
    let dir = TempDir::new();
    let run_spec = spec(
        "for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do echo tick >&2; sleep 0.2; done",
        &dir,
    );
    // Without counting stderr growth, the empty log would make the run Hung past the window.
    assert_eq!(run_clean(&run_spec, &CleanRun::default()).outcome, Outcome::Exited { code: 0 });
}
