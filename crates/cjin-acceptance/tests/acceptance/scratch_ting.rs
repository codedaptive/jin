use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

pub(super) struct ScratchTing {
    dir: TempDir,
}

impl ScratchTing {
    pub fn new() -> Self {
        let scratch = Self { dir: tempfile::tempdir().unwrap() };
        for folder in ["home", "ting"] {
            fs::create_dir(scratch.dir.path().join(folder)).unwrap();
        }
        scratch
    }

    pub fn ting(&self) -> Command {
        let mut command = Command::new(env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into()));
        self.private(&mut command);
        command
    }

    pub fn home(&self) -> PathBuf {
        self.dir.path().join("home")
    }

    pub fn private(&self, command: &mut Command) {
        keep_toolchains(command);
        command.env("HOME", self.home()).env("CCTING_STATE_DIR", self.dir.path().join("ting"));
    }
}

impl Drop for ScratchTing {
    fn drop(&mut self) {
        let _ = self.ting().args(["daemon", "--stop"]).output();
    }
}

fn keep_toolchains(command: &mut Command) {
    let home = env::var_os("HOME").map(PathBuf::from);
    for (var, built, under_home) in [
        ("RUSTUP_HOME", option_env!("RUSTUP_HOME"), Some(".rustup")),
        ("CARGO_HOME", option_env!("CARGO_HOME"), Some(".cargo")),
        ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"), None),
    ] {
        if env::var_os(var).is_some() {
            continue;
        }
        let value = built.map(PathBuf::from).or_else(|| Some(home.as_ref()?.join(under_home?)));
        if let Some(value) = value {
            command.env(var, value);
        }
    }
}
