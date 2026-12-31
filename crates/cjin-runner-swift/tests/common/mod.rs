#![allow(dead_code)]
use cjin_runner_swift::{Built, Record, TestBuilds};
use std::{fs, path::{Path, PathBuf}, process::Command, time::{SystemTime, UNIX_EPOCH}};

pub struct Sandbox(pub PathBuf);

impl Sandbox {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!("jin-swift-drop-{}-{}",
            std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

pub fn git(top: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    procio::clear_git_overrides(&mut command);
    let output = command.arg("-C").arg(top).args(args).env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid").env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid").output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

pub fn pend_then_drop(dir: &Sandbox, before_drop: impl FnOnce()) -> (PathBuf, PathBuf) {
    git(&dir.0, &["init", "-q"]);
    git(&dir.0, &["commit", "-q", "--allow-empty", "-m", "C"]);
    let commit = git(&dir.0, &["rev-parse", "HEAD"]);
    let cache = dir.0.join("swift/cache/pkg").join(&commit);
    let builds = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let slot = builds.hold("pkg").unwrap();
    fs::write(slot.join("product"), "built").unwrap();
    let mut record = Record { manifest: "manifest".into(), resolved: "resolved".into(), ..Record::default() };
    for name in ["Lib", "LibTests"] {
        record.targets.insert(name.into(), Built { module: name.into(), files: [("file:source".into(), "old".into())].into() });
    }
    builds.pend("pkg", &record);
    before_drop();
    drop(builds);
    (cache, slot)
}
