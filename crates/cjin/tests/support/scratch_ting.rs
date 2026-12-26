use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub struct ScratchTing {
    dir: scratch_procs::StateTemp,
}

impl ScratchTing {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::with_script(false)
    }

    #[allow(dead_code)]
    pub fn marking() -> Self {
        Self::with_script(true)
    }

    fn with_script(marking: bool) -> Self {
        let scratch = Self { dir: scratch_procs::StateTemp::new(tempfile::tempdir().unwrap()) };
        for folder in ["home", "jin", "bin"] {
            fs::create_dir(scratch.dir.path().join(folder)).unwrap();
        }
        let root = scratch.dir.path().to_str().unwrap();
        let real = std::env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into());
        let windows = format!(
            "@echo off\r\nset \"HOME={0}\\home\"\r\nset \"CCTING_STATE_DIR={0}\\ting\"\r\nset \"CCTING_DAEMON_RETRY_MS=0\"\r\n\"{1}\" %*\r\nexit /b %ERRORLEVEL%\r\n",
            batch_safe(root), batch_safe(&real)
        );
        let (root, real) = (root.replace('\'', "'\\''"), real.replace('\'', "'\\''"));
        scratch.write_wrapper(&format!(
            "#!/bin/sh\nHOME='{root}/home' CCTING_STATE_DIR='{root}/ting' CCTING_DAEMON_RETRY_MS=0 exec '{real}' \"$@\"\n"
        ), &windows);
        if marking {
            scratch.mark();
        }
        scratch
    }

    #[allow(dead_code)]
    pub fn mark(&self) {
        let marker = self.dir.path().join("marker");
        let marker = marker.to_str().unwrap();
        let windows = format!("@echo off\r\n>>\"{}\" echo %*\r\nexit /b 2\r\n", batch_safe(marker));
        let marker = marker.replace('\'', "'\\''");
        self.write_wrapper(&format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{marker}'\nexit 2\n"), &windows);
    }

    #[allow(dead_code)]
    pub fn write_wrapper(&self, unix: &str, windows: &str) {
        fs::write(self.wrapper(), if cfg!(windows) { windows } else { unix }).unwrap();
        #[cfg(unix)]
        fs::set_permissions(self.wrapper(), fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[allow(dead_code)]
    pub fn marker(&self) -> Option<String> {
        fs::read_to_string(self.dir.path().join("marker")).ok()
    }

    #[allow(dead_code)]
    pub fn jin_state(&self) -> PathBuf {
        self.dir.path().join("jin")
    }

    #[allow(dead_code)]
    pub fn ting_state(&self) -> PathBuf {
        self.dir.path().join("ting")
    }

    pub fn wrapper(&self) -> PathBuf {
        self.dir.path().join("bin").join(if cfg!(windows) { "ccting.cmd" } else { "ccting" })
    }

    pub fn ting(&self) -> Command {
        Command::new(self.wrapper())
    }

    #[allow(dead_code)]
    pub fn call(&self, verb: &str, top: &Path) -> Output {
        let mut command = self.ting();
        command.arg(verb).arg(top);
        scratch_procs::output_via_files(&mut command).unwrap_or_else(|e| panic!("{command:?}: {e}"))
    }

    #[allow(dead_code)]
    pub fn tool_faults(&self) -> String {
        fs::read_to_string(self.dir.path().join("home").join(".local/state/code-chi/tool-faults.log")).unwrap_or_default()
    }

    #[allow(dead_code)]
    pub fn cjin(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
        command.env("CJIN_CCTING", self.wrapper()).env("CJIN_STATE_DIR", self.dir.path().join("jin")).env_remove("CJIN_CONFIG");
        keep_toolchains(&mut command);
        command.env("HOME", self.dir.path().join("home")).env("CCTING_DAEMON_RETRY_MS", "0");
        command
    }
}

#[allow(dead_code)]
pub fn write_program(base: &Path, unix: &str, windows: &str) -> PathBuf {
    let path = if cfg!(windows) { PathBuf::from(format!("{}.cmd", base.display())) } else { base.to_path_buf() };
    fs::write(&path, if cfg!(windows) { windows } else { unix }).unwrap();
    #[cfg(unix)]
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

pub fn batch_safe(path: &str) -> &str {
    assert!(!cfg!(windows) || !path.contains(['%', '&', '^', '!', '"']), "{path}: the .cmd fixture does not escape % & ^ ! or \"");
    path
}

#[allow(dead_code)]
pub fn batch_path(path: &Path) -> String {
    let text = path.to_str().unwrap();
    let plain = match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(text).to_string(),
    };
    batch_safe(&plain).to_string()
}

fn keep_toolchains(command: &mut Command) {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    for (var, built, under_home) in [
        ("RUSTUP_HOME", option_env!("RUSTUP_HOME"), Some(".rustup")),
        ("CARGO_HOME", option_env!("CARGO_HOME"), Some(".cargo")),
        ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"), None),
    ] {
        if std::env::var_os(var).is_some() {
            continue;
        }
        let value = built.map(PathBuf::from).or_else(|| Some(home.as_ref()?.join(under_home?)));
        if let Some(value) = value {
            command.env(var, value);
        }
    }
}

impl Drop for ScratchTing {
    fn drop(&mut self) {
        scratch_procs::stop_daemon(|| self.ting(), &self.dir.state_dir());
    }
}
