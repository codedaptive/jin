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

fn spec(cmd: Cmd, dir: &TempDir) -> RunSpec {
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(2);
    spec.limit = Some(Duration::from_secs(60));
    spec.kill_grace = Duration::from_secs(1);
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

fn shell(script: &str) -> Cmd {
    Cmd { args: vec!["-c".into(), script.into()], ..Cmd::new("sh") }
}

#[test]
fn run_clean_filters_or_inherits_the_environment() {
    std::env::set_var("TENSILE_ZIT_LISTED", "listed-value");
    std::env::set_var("TENSILE_ZIT_UNLISTED", "unlisted-value");

    for (name, clean, expected) in [
        (
            "allowlist",
            CleanRun {
                keep_env: Some(vec!["PATH".into(), "TENSILE_ZIT_LISTED".into()]),
                ..CleanRun::default()
            },
            "listed-value\nunset\nown-value\n",
        ),
        ("inherit", CleanRun::default(), "listed-value\nunlisted-value\nown-value\n"),
    ] {
        let dir = TempDir::new();
        let mut cmd = shell(
            "printf '%s\\n' \"${TENSILE_ZIT_LISTED-unset}\" \"${TENSILE_ZIT_UNLISTED-unset}\" \"${TENSILE_ZIT_OWN-unset}\"",
        );
        cmd.cwd = Some(dir.0.clone());
        cmd.env.push(("TENSILE_ZIT_OWN".into(), "own-value".into()));
        let report = run_clean(&spec(cmd, &dir), &clean);
        assert_eq!(report.outcome, Outcome::Exited { code: 0 }, "{name}");
        assert_eq!(fs::read_to_string(dir.path("output.log")).unwrap(), expected, "{name}");
    }
}
