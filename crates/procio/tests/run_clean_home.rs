#![cfg(unix)]

use procio::{run_clean, CleanRun, Cmd, Outcome, RunSpec};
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

fn spec(cmd: Cmd, dir: &TempDir) -> RunSpec {
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(600);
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
fn run_clean_removes_scratch_home_after_exit_or_limit() {
    for (name, script, limit, expected) in [
        (
            "exit",
            "printf '%s\\n' \"$HOME\"; echo x > \"$HOME/f\" && cat \"$HOME/f\" && printf '%s\\n' \"$TMPDIR\"",
            Duration::from_secs(60),
            Outcome::Exited { code: 0 },
        ),
        (
            "limit",
            "printf '%s\\n' \"$HOME\"; echo x > \"$HOME/f\" || exit 1; exec sleep 30",
            Duration::from_secs(1),
            Outcome::OverLimit,
        ),
    ] {
        let dir = TempDir::new();
        let mut cmd = shell(script);
        cmd.cwd = Some(dir.0.clone());
        let mut run_spec = spec(cmd, &dir);
        run_spec.limit = Some(limit);
        let clean = CleanRun { keep_env: Some(vec!["PATH".into()]), scratch_home: true };
        let report = run_clean(&run_spec, &clean);
        assert_eq!(report.outcome, expected, "{name}");
        assert!(dir.path("output.log").is_file(), "{name}");
        let log = fs::read_to_string(dir.path("output.log")).unwrap();
        let mut lines = log.lines();
        let home = Path::new(lines.next().unwrap());
        assert!(home.is_absolute(), "{name}: {log}");
        assert_ne!(Some(home.as_os_str()), std::env::var_os("HOME").as_deref(), "{name}");
        assert!(!home.exists(), "{name}: {}", home.display());
        if name == "exit" {
            assert_eq!(lines.next(), Some("x"), "{name}");
            assert_eq!(lines.next().map(Path::new), Some(home.join("tmp").as_path()), "{name}");
        }
        assert_eq!(lines.next(), None, "{name}: {log}");
    }
}
