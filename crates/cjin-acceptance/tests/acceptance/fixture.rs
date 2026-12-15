// codechi:test rit
//! Keep the fixture, its build output and its store separate from the worker's own proof.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use tempfile::TempDir;

pub(super) struct Repo {
    home: TempDir,
    pub root: PathBuf,
}

impl Repo {
    /// Cargo probes every ancestor of a fixture for configuration. Keep the nested
    /// repositories in this crate's ignored output, outside the outer Cargo target.
    pub fn new(config: &str) -> Self {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/fixtures");
        fs::create_dir_all(&base).unwrap();
        let home = tempfile::tempdir_in(base).unwrap();
        let root = home.path().join("repo");
        fs::create_dir(&root).unwrap();
        let repo = Self { home, root };
        repo.git(&["init", "-b", "main"]);
        repo.git(&["config", "user.name", "Fixture"]);
        repo.git(&["config", "user.email", "fixture@example.invalid"]);
        repo.write("jin.toml", config);
        repo
    }

    pub fn write(&self, file: &str, text: &str) {
        let path = self.root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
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

    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        cmd.current_dir(&self.root)
            .env_remove("CJIN_CONFIG")
            .env("CARGO", env!("CARGO"))
            .env("CARGO_PROFILE_TEST_DEBUG", "0")
            .env("CARGO_INCREMENTAL", "0")
            .env("CJIN_STATE_DIR", self.home.path().join("state"))
            .env("CARGO_TARGET_DIR", self.home.path().parent().unwrap().join("cargo-target"));
        cmd
    }

    pub fn cjin(&self, args: &[&str]) -> Command {
        let mut cmd = self.command(&env::var("CJIN_BIN").expect("set CJIN_BIN as in README.md"));
        cmd.args(args);
        cmd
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
