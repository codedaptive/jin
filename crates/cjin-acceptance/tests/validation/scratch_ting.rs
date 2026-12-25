use std::env;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) struct ScratchTing {
    dir: scratch_procs::StateTemp,
    program: PathBuf,
    calls: AtomicUsize,
}

impl ScratchTing {
    pub fn new() -> Self {
        Self::with_program(env::var_os("CJIN_CCTING").map(PathBuf::from).unwrap_or_else(|| "ccting".into()))
    }

    pub fn with_program(program: PathBuf) -> Self {
        let dir = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
        let scratch = Self { dir, program, calls: AtomicUsize::new(0) };
        for folder in ["home", "calls"] {
            fs::create_dir(scratch.dir.path().join(folder)).unwrap();
        }
        scratch
    }

    pub fn call<I, S>(&self, args: I) -> Output
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let call = self.calls.fetch_add(1, Ordering::Relaxed);
        let [out, err] = ["out", "err"].map(|end| self.dir.path().join("calls").join(format!("{call}.{end}")));
        let mut cmd = self.ting();
        cmd.args(args).stdout(File::create(&out).unwrap()).stderr(File::create(&err).unwrap());
        let status = cmd.spawn().unwrap_or_else(|e| panic!("{cmd:?}: {e}")).wait().unwrap();
        Output { status, stdout: fs::read(out).unwrap(), stderr: fs::read(err).unwrap() }
    }

    fn ting(&self) -> Command {
        let mut command = Command::new(&self.program);
        self.private(&mut command);
        command.stdin(Stdio::null());
        command
    }

    pub fn private(&self, command: &mut Command) {
        keep_toolchains(command);
        command
            .env("HOME", self.dir.path().join("home"))
            .env("CCTING_STATE_DIR", self.dir.state_dir())
            .env("CCTING_DAEMON_RETRY_MS", "0");
    }
}

impl Drop for ScratchTing {
    fn drop(&mut self) {
        let quiet = || {
            let mut command = self.ting();
            command.stdout(Stdio::null()).stderr(Stdio::null());
            command
        };
        scratch_procs::stop_daemon(quiet, &self.dir.state_dir());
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
