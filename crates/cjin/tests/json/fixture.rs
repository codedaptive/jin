// codechi:test rit
use crate::cjin_under_test::cjin_under_test;
use crate::scratch_ting::ScratchTing;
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
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
