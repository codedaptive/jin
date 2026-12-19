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

    pub fn wrapper(&self) -> PathBuf {
        self.dir.path().join("bin/ccting")
    }

    pub fn ting(&self) -> Command {
        Command::new(self.wrapper())
    }

    pub fn cjin(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cjin"));
        command.env("CJIN_CCTING", self.wrapper()).env("CJIN_STATE_DIR", self.dir.path().join("jin")).env_remove("CJIN_CONFIG");
        command
    }
}

impl Drop for ScratchTing {
    fn drop(&mut self) {
        let _ = self.ting().args(["daemon", "--stop"]).output();
    }
}
