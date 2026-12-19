// codechi:test zit
#![cfg(unix)]
use std::time::{Duration, Instant};
use std::{env, fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};

struct KillSleeper(PathBuf);

impl Drop for KillSleeper {
    fn drop(&mut self) {
        if let Ok(pid) = fs::read_to_string(&self.0) {
            let _ = Command::new("/bin/kill").arg(pid.trim()).output();
        }
    }
}

#[test]
fn git_failures_and_deadlines_are_tool_faults() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir(&repo).unwrap();
    for args in [
        vec!["init"],
        vec!["config", "user.name", "Test User"],
        vec!["config", "user.email", "test@example.invalid"],
        vec!["commit", "--allow-empty", "-m", "initial"],
    ] {
        let out = Command::new("git").env("GIT_CONFIG_GLOBAL", "/dev/null").arg("-C").arg(&repo).args(args).output().unwrap();
        assert!(out.status.success());
    }
    let missing = cjin_runner::commit_of(&repo, "no-such-rev").unwrap_err();
    assert!(missing.starts_with("4:git rev-parse"), "{missing}");
    let invalid = cjin_runner::is_ancestor(&repo, "0000000000000000000000000000000000000000", "HEAD").unwrap_err();
    assert!(invalid.starts_with("4:git merge-base"), "{invalid}");

    let git = dir.path().join("git");
    let _cleanup = KillSleeper(dir.path().join("pid"));
    fs::write(&git, "#!/bin/sh\necho $$ > \"${0%/*}/pid\"\nexec sleep 30\n").unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    let path = env::var_os("PATH").unwrap();
    env::set_var("PATH", env::join_paths(std::iter::once(dir.path().to_owned()).chain(env::split_paths(&path))).unwrap());
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(1));
    let timeout = cjin_runner::commit_of(&repo, "HEAD").unwrap_err();
    assert!(timeout.starts_with("4:git rev-parse"), "{timeout}");
    assert!(timeout.contains("--within"), "{timeout}");
}
