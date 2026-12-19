use crate::{cjin_under_test::cjin_under_test, scratch_ting::ScratchTing};
use std::{fs, path::PathBuf, process::Command};
use tempfile::TempDir;

pub struct Fixture {
    pub repo: TempDir,
    pub home: TempDir,
    pub xdg: TempDir,
    pub ting: ScratchTing,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        for args in [&["init", "-q"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "--allow-empty", "-qm", "one"]] {
            assert!(Command::new("git").current_dir(repo.path()).env("HOME", home.path()).args(args).status().unwrap().success());
        }
        Self { repo, home, xdg: tempfile::tempdir().unwrap(), ting: ScratchTing::new() }
    }

    pub fn command(&self) -> Command {
        let mut cmd = cjin_under_test(&self.ting.cjin());
        cmd.current_dir(self.repo.path()).env("HOME", self.home.path()).env("XDG_STATE_HOME", self.xdg.path())
            .env("CCTING_STATE_DIR", self.xdg.path().join("ting-state"));
        cmd
    }

    pub fn unready_ting(&self) {
        fs::write(self.repo.path().join("jin.toml"), "levels=['zut']\n").unwrap();
        fs::write(self.ting.wrapper(), "#!/bin/sh\ncase \"$1\" in\n status) echo '{\"initialized\":false}' ;;\n checkpoint) echo '{\"fresh\":true,\"pending\":0}' ;;\n --version) echo '1.0.1 (fixture)' ;;\n tests) echo '{\"tests\":[]}' ;;\n *) echo 'Ting not initialized in fixture' >&2; exit 1 ;;\nesac\n").unwrap();
    }

    pub fn log(&self) -> PathBuf {
        self.home.path().join(".local/state/code-chi/tool-faults.log")
    }
}
