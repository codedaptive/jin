// codechi:test rit
use ccsrv_db::OpenMode;
use crate::cjin_under_test::cjin_under_test;
use crate::scratch_ting::ScratchTing;
use cjin_store_db::{open_store, Database};
use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

pub(super) struct Fixture(pub(super) PathBuf, ScratchTing);

impl Fixture {
    pub(super) fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("gate-{}-{n}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let fixture = Self(dir, ScratchTing::new());
        fixture.config("levels=['zut','zit','rit']");
        fixture
    }

    pub(super) fn config(&self, config: &str) {
        fs::write(self.0.join("jin.toml"), config).unwrap();
    }

    pub(super) fn command(&self) -> Command {
        let mut cmd = cjin_under_test(&self.1.cjin());
        cmd.env("CJIN_CONFIG", self.0.join("jin.toml")).env("CJIN_STATE_DIR", &self.0);
        cmd
    }

    pub(super) fn run(&self, repo: &std::path::Path, args: &[&str], exit: i32) -> Value {
        let out = self.command().current_dir(repo).args(args).arg("--json").output().unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        let value: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|err| panic!("{err}: {out:?}"));
        assert_eq!(value["exit"], exit);
        for key in ["inventory", "answered", "ran", "remaining"] {
            assert!(value[key].is_u64(), "{key}: {value}");
        }
        for key in ["tests", "feedback", "findings"] {
            assert!(value[key].is_array(), "{key}: {value}");
        }
        assert!(value.get("refusal").is_some());
        value
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

impl Fixture {
    pub(super) fn store(&self, id: &str) -> Database {
        open_store(&self.0, id, id, OpenMode::Write).unwrap()
    }
}
