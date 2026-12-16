// codechi:test rit
//! Keep the fixture, its build output and its store separate from the worker's own proof.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Mutex;
use tempfile::TempDir;

pub(super) struct Repo {
    home: TempDir,
    pub root: PathBuf,
    /// The Cargo build folder: the fixture's own, since Jin never waits for another cjin on a shared one (ruling 50).
    pub target: PathBuf,
}

/// The fixtures alive in this process, and whether Ting's server was running in this home before the first of them.
/// Every ccting command (the fixture's `init` and `sync`, the `tests` and `affected` that `cjin` asks) answers through
/// Ting's server, one per home, starting it when none runs, and the server outlives the command. Under `cjin` a test
/// runs with a scratch home, where none runs, so each test left `ccting serve` and its `ccting builder` running. The
/// last fixture to go stops the server when none ran before the first came; a server that was running is left alone.
static TING: Mutex<(usize, bool)> = Mutex::new((0, false));

fn ting() -> String {
    env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into())
}

/// Whether Ting's server runs in this home.
fn serving() -> bool {
    let out = Command::new(ting()).arg("daemon").output().unwrap_or_else(|e| panic!("{} daemon: {e}", ting()));
    String::from_utf8_lossy(&out.stdout).trim_start().starts_with("pid ")
}

impl Drop for Repo {
    fn drop(&mut self) {
        let mut live = TING.lock().unwrap_or_else(|e| e.into_inner());
        live.0 -= 1;
        if live.0 == 0 && !live.1 {
            let _ = Command::new(ting()).args(["daemon", "--stop"]).output();
        }
    }
}

impl Repo {
    /// Cargo probes every ancestor of a fixture for configuration. Keep the nested
    /// repositories in this crate's ignored output, outside the outer Cargo target.
    pub fn new(config: &str) -> Self {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/fixtures");
        fs::create_dir_all(&base).unwrap();
        let home = tempfile::tempdir_in(base).unwrap();
        {
            let mut live = TING.lock().unwrap_or_else(|e| e.into_inner());
            if live.0 == 0 {
                live.1 = serving();
            }
            live.0 += 1;
        }
        let root = home.path().join("repo");
        fs::create_dir(&root).unwrap();
        let target = home.path().join("cargo-target");
        let repo = Self { home, root, target };
        repo.git(&["init", "-b", "main"]);
        repo.git(&["config", "user.name", "Fixture"]);
        repo.git(&["config", "user.email", "fixture@example.invalid"]);
        fs::write(repo.root.join(".git/info/exclude"), ".ccting/\n").unwrap();
        repo.write("jin.toml", &format!("levels=['zut','zit','rit']\n{config}"));
        repo
    }

    /// Writes `text` to `file`; a test file (`tests/<name>.rs`, `test_<name>.py`) first declares its level, zut.
    pub fn write(&self, file: &str, text: &str) {
        let path = self.root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let name = file.rsplit('/').next().unwrap();
        let header = if file.contains("tests/") && name.ends_with(".rs") {
            "// codechi:test zut\n"
        } else if name.starts_with("test_") && name.ends_with(".py") {
            "# codechi:test zut\n"
        } else {
            ""
        };
        let text = if text.starts_with(header) { text.to_string() } else { format!("{header}{text}") };
        fs::write(path, text).unwrap();
    }

    pub fn git(&self, args: &[&str]) {
        let mut git = Command::new("git");
        git.current_dir(&self.root).args(args);
        run(&mut git, 0);
    }

    /// Track the inputs before discovery, including the fixture's own Cargo lock file.
    pub fn commit(&self) {
        if self.root.join("Cargo.toml").is_file() {
            run(self.command("cargo").args(["generate-lockfile", "--offline"]), 0);
        }
        self.git(&["add", "-A"]);
        self.git(&["commit", "-m", "fixture"]);
    }

    /// Every command the fixture starts uses the toolchain that built these tests: `CARGO`, and rustup's home and
    /// toolchain when rustup chose it. Under `cjin` a test runs with a scratch home, where rustup's proxies find no
    /// toolchain.
    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        for (var, value) in [("RUSTUP_HOME", option_env!("RUSTUP_HOME")), ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"))] {
            if let Some(value) = value {
                cmd.env(var, value);
            }
        }
        cmd.current_dir(&self.root)
            .env_remove("CJIN_CONFIG")
            .env("CARGO", env!("CARGO"))
            .env("CARGO_PROFILE_TEST_DEBUG", "0")
            .env("CARGO_INCREMENTAL", "0")
            .env("CJIN_STATE_DIR", self.home.path().join("state"))
            .env("CARGO_TARGET_DIR", &self.target);
        cmd
    }

    /// The command `cjin <args>`. `prove` and `proven` are at level zut unless `args` name a level, and Ting's index
    /// of the fixture is brought up to date first.
    pub fn cjin(&self, args: &[&str]) -> Command {
        let mut cmd = self.command(&env::var("CJIN_BIN").expect("set CJIN_BIN as in README.md"));
        cmd.args(args);
        if matches!(args.first(), Some(&"prove" | &"proven")) {
            self.index();
            if !args.contains(&"--level") {
                cmd.args(["--level", "zut"]);
            }
        }
        cmd
    }

    /// Ting's index of the fixture, made or synced.
    pub fn index(&self) {
        let verb = if self.root.join(".ccting").is_dir() { "sync" } else { "init" };
        run(Command::new(ting()).arg(verb).arg(&self.root), 0);
    }

    pub fn text(&self, args: &[&str], exit: i32) -> String {
        run(&mut self.cjin(args), exit)
    }
}

#[track_caller]
pub(super) fn run(cmd: &mut Command, exit: i32) -> String {
    let output = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    checked(output, exit)
}

#[track_caller]
pub(super) fn checked(output: Output, exit: i32) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(exit), "{stdout}{stderr}");
    format!("{stdout}{stderr}")
}
