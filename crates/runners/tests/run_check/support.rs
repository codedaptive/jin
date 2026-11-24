use checks::{Check, Cover, Kind};
use runners::{run_check, CheckRun, RunOptions, Watch};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

pub const PASSING_XML: &str =
    "<testsuite tests=\"1\"><testcase name=\"passes_again\"/></testsuite>";
pub const FAILING_XML: &str =
    "<testsuite tests=\"1\" failures=\"1\"><testcase name=\"fails_now\"><failure message=\"bad\"/></testcase></testsuite>";

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new() -> Self {
        let name = format!(
            "tensile-runners-{}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("repo")).unwrap();
        fs::create_dir(path.join("scratch")).unwrap();
        assert!(Command::new("git").args(["init", "-q"]).current_dir(path.join("repo")).status().unwrap().success());
        Self(path)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join("repo").join(name)
    }

    pub fn outside(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn run(&self, check: &Check) -> CheckRun {
        self.run_with(check, &RunOptions::default())
    }

    /// Runs under the spec's hang window (`Watch::default`, 600 s), so a real build that goes quiet on a loaded
    /// machine is not stopped as hung; a test that needs a short window uses `run_watched`.
    pub fn run_with(&self, check: &Check, options: &RunOptions) -> CheckRun {
        let watch = Watch {
            hang_window: Watch::default().hang_window,
            tick: Duration::from_millis(100),
            kill_grace: Duration::from_secs(1),
            alive_every: None,
            pass_through: false,
        };
        self.run_watched(check, options, &watch)
    }

    pub fn run_watched(&self, check: &Check, options: &RunOptions, watch: &Watch) -> CheckRun {
        run_check(check, &self.path(""), &self.outside("output.log"), &self.outside("scratch"), watch, options)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

pub fn check(kind: Kind, runner: Option<&str>, command: &[&str]) -> Check {
    Check {
        id: "example".into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: command.iter().map(|word| (*word).into()).collect(),
        kind,
        runner: runner.map(str::to_owned),
        cover: Cover::Repository,
        starts: None,
        also: vec![],
        outside: vec![],
        ignore: vec![],
        env: BTreeMap::new(),
        tools: vec![],
        level: None,
        // A run past its limit is recorded as hung, so the limit matches the hang window: a working build on a
        // loaded machine is not stopped, and a stuck one still ends.
        limit_secs: Some(600),
        results: None,
        broken_when: vec![],
        platforms: vec![],
        fresh: None,
        parallel: false,
        signed: false,
    }
}

pub fn junit_check(script: &str) -> Check {
    let mut check = check(Kind::Test, Some("junit"), &["sh", "-c", script]);
    check.results = Some("results.xml".into());
    check
}

pub fn assert_gone(pid: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let output = Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
        let state = String::from_utf8(output.stdout).unwrap();
        if state.trim().is_empty() || state.trim_start().starts_with('Z') {
            return;
        }
        assert!(Instant::now() < deadline, "process {pid} still exists: {state}");
        thread::sleep(Duration::from_millis(100));
    }
}
