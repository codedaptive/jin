use checks::{Check, Cover, Kind};
use runners::{run_check, CheckRun, RunOptions, Watch};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

pub const PASSING_XML: &str =
    "<testsuite tests=\"1\"><testcase name=\"passes_again\"/></testsuite>";
pub const FAILING_XML: &str = concat!(
    "<testsuite tests=\"1\" failures=\"1\">",
    "<testcase name=\"fails_now\"><failure message=\"bad\"/></testcase></testsuite>"
);

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new() -> Self {
        let name = format!(
            "jin-runners-{}-{}-{}",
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

    /// Runs with a short tick and grace; the hang window is the check's `idle_secs`, 600 s from `check()`, so a real
    /// build that goes quiet on a loaded machine is not stopped as hung. A test that needs a short window sets
    /// `idle_secs` on its check.
    pub fn run_with(&self, check: &Check, options: &RunOptions) -> CheckRun {
        let watch = Watch {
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

/// Runs git in `dir`'s repository without system or global config, with a scratch HOME; failures show stderr.
pub fn git(dir: &TempDir, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir.path(""))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", dir.outside("no-global-config"))
        .env("HOME", dir.outside("scratch"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

/// Fails the test when `program --version` does not run and exit 0: a missing tool is "could not finish", never a
/// pass. The check that runs the test declares the tool in its jin.toml tools (cargo excepted: the cargo runner adds
/// it), so a machine without it gets "not available" before any test runs. The program is the file `procio::which`
/// finds on PATH: on Windows that reads PATHEXT, so `vitest` is npm's `vitest.cmd` shim, which a bare
/// `Command::new("vitest")` does not find.
pub fn require_tool(program: &str) {
    let runs = procio::which(program)
        .is_some_and(|path| Command::new(path).arg("--version").output().is_ok_and(|output| output.status.success()));
    assert!(runs, "could not finish: {program} --version did not run and exit 0");
}

/// The `--config` pairs every jj call in these tests passes, so no user or team config changes what a setup builds:
/// a fixed author, and auto-track of every file so a new file lands in `@` at the next snapshot.
pub const JJ_CONFIG: [&str; 6] = [
    "--config",
    "user.name=t",
    "--config",
    "user.email=t@example.invalid",
    "--config",
    "snapshot.auto-track=all()",
];

/// Runs jj with `JJ_CONFIG` and `args` in `dir` and returns its stdout; fails the test with jj's stderr if it exits
/// non-zero.
pub fn jj(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("jj").args(JJ_CONFIG).args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "jj {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

impl Drop for TempDir {
    fn drop(&mut self) {
        make_removable(&self.0);
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// Gives every folder under `path` owner read, write and search, so `remove_dir_all` can list and remove its entries
/// (on unix a folder's entries can be removed only when it has write and search; a file's own mode does not matter).
/// Files get owner write too, which removal does not need. The tools a launcher test runs (hatch, uv, pip) can leave
/// read-only folders in the HOME and caches the fixture puts in the TempDir. Symbolic links are not followed, so
/// nothing outside the TempDir changes. Nothing is done on other platforms: this is a unix permission case.
fn make_removable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let Ok(meta) = fs::symlink_metadata(path) else { return };
        if meta.file_type().is_symlink() {
            return;
        }
        let wanted = if meta.is_dir() { 0o700 } else { 0o200 };
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(meta.permissions().mode() | wanted));
        if meta.is_dir() {
            for entry in fs::read_dir(path).into_iter().flatten().flatten() {
                make_removable(&entry.path());
            }
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

pub fn check(kind: Kind, runner: Option<&str>, command: &[&str]) -> Check {
    let mut check = Check::new(
        "example".into(),
        "jin.toml".into(),
        command.iter().map(|word| (*word).into()).collect(),
        kind,
        Cover::Repository,
    );
    check.runner = runner.map(str::to_owned);
    // A run past its limit is recorded as hung, so the limit matches the check's default idle of 600 s: a working
    // build on a loaded machine is not stopped, and a stuck one still ends.
    check.limit_secs = Some(600);
    check
}

/// The words that run `unix` with `sh -c`, or `windows` with `cmd /C` on Windows.
pub fn shell<'a>(unix: &'a str, windows: &'a str) -> [&'a str; 3] {
    if cfg!(windows) { ["cmd", "/C", windows] } else { ["sh", "-c", unix] }
}

/// Writes a script and returns its path: on Unix `path` itself, `#!/bin/sh` then `unix`, mode 0o755; on Windows
/// `path` with `.cmd` appended, `@echo off` then `windows`, so the name as written still finds it through PATHEXT.
pub fn script(path: &Path, unix: &str, windows: &str) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = windows;
        fs::write(path, format!("#!/bin/sh\n{unix}")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        path.to_path_buf()
    }
    #[cfg(windows)]
    {
        let _ = unix;
        let mut name = path.as_os_str().to_owned();
        name.push(".cmd");
        fs::write(&name, format!("@echo off\r\n{windows}")).unwrap();
        PathBuf::from(name)
    }
}

/// A junit check whose command is `shell(unix, windows)` and whose results file is `results.xml`.
pub fn junit_check(unix: &str, windows: &str) -> Check {
    let mut check = check(Kind::Test, Some("junit"), &shell(unix, windows));
    check.results = Some("results.xml".into());
    check
}

pub fn assert_gone(pid: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while let Some(listed) = still_listed(pid) {
        assert!(Instant::now() < deadline, "process {pid} still exists: {listed}");
        thread::sleep(Duration::from_millis(100));
    }
}

/// What the system lists for `pid` while it still runs; `None` once it is gone (on Unix a zombie runs nothing, so it
/// counts as gone).
fn still_listed(pid: &str) -> Option<String> {
    #[cfg(unix)]
    {
        let output = Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
        let state = String::from_utf8(output.stdout).unwrap();
        (!state.trim().is_empty() && !state.trim_start().starts_with('Z')).then_some(state)
    }
    #[cfg(windows)]
    {
        let output = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/NH"]).output().unwrap();
        let listed = String::from_utf8_lossy(&output.stdout).into_owned();
        listed.split_whitespace().any(|word| word == pid).then_some(listed)
    }
}

/// Writes `cargo` and `rustc` shims beside the repository that each add the folder they run in to `cwds` and print
/// `<tool> 1.99.0 (shim)`: `pwd -P` on Unix, `cd` (which prints the folder) on Windows.
pub fn cwd_shims(dir: &TempDir) {
    let cwds = dir.outside("cwds").to_str().unwrap().to_owned();
    for (tool, version) in [("cargo", "cargo 1.99.0 (shim)"), ("rustc", "rustc 1.99.0 (shim)")] {
        script(
            &dir.outside(tool),
            &format!("pwd -P >> '{}'\nprintf '%s\\n' '{version}'\n", cwds.replace('\'', "'\\''")),
            &format!("cd>>\"{cwds}\"\r\necho {version}\r\n"),
        );
    }
}

/// The forms a folder `path` takes in a line a shim wrote: its canonical form on Unix, as `pwd -P` prints. On Windows
/// both the path as given and its canonical form without the `\\?\` prefix, because the form `cd` prints is not fixed.
pub fn folder_forms(path: &Path) -> Vec<PathBuf> {
    let canonical = fs::canonicalize(path).unwrap();
    if !cfg!(windows) {
        return vec![canonical];
    }
    let plain = canonical.to_str().unwrap().strip_prefix(r"\\?\").map(PathBuf::from);
    vec![path.to_path_buf(), plain.unwrap_or(canonical)]
}
