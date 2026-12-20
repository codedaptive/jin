use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

pub struct ScratchTing {
    dir: tempfile::TempDir,
}

impl ScratchTing {
    pub fn new() -> Self {
        let scratch = Self { dir: tempfile::tempdir().unwrap() };
        for folder in ["home", "ting", "jin", "bin"] {
            fs::create_dir(scratch.dir.path().join(folder)).unwrap();
        }
        let root = scratch.dir.path().to_str().unwrap().replace('\'', "'\\''");
        let real = std::env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into()).replace('\'', "'\\''");
        fs::write(scratch.wrapper(), format!(
            "#!/bin/sh\nHOME='{root}/home' CCTING_STATE_DIR='{root}/ting' exec '{real}' \"$@\"\n"
        )).unwrap();
        fs::set_permissions(scratch.wrapper(), fs::Permissions::from_mode(0o755)).unwrap();
        scratch
    }

    #[allow(dead_code)]
    pub fn marking() -> Self {
        let scratch = Self { dir: tempfile::tempdir().unwrap() };
        for folder in ["home", "ting", "jin", "bin"] {
            fs::create_dir(scratch.dir.path().join(folder)).unwrap();
        }
        let root = scratch.dir.path().to_str().unwrap().replace('\'', "'\\''");
        fs::write(scratch.wrapper(), format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{root}/marker'\nexit 2\n"
        )).unwrap();
        fs::set_permissions(scratch.wrapper(), fs::Permissions::from_mode(0o755)).unwrap();
        scratch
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
        self.dir.path().join("bin/ccting")
    }

    pub fn ting(&self) -> Command {
        Command::new(self.wrapper())
    }

    pub fn cjin(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
        command.env("CJIN_CCTING", self.wrapper()).env("CJIN_STATE_DIR", self.dir.path().join("jin")).env_remove("CJIN_CONFIG");
        keep_toolchains(&mut command);
        command.env("HOME", self.dir.path().join("home"));
        command
    }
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
        let _ = self.ting().args(["daemon", "--stop"]).output();
    }
}
