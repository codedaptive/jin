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
fn git_failures_are_tool_faults_and_the_bound_is_not() {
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
    let missing = cjin_runner::commit_met(&repo, "no-such-rev").unwrap_err();
    let cjin_runner::StepFault::Tool(missing) = missing else { panic!("unexpected {missing:?}") };
    assert!(missing.cause.starts_with("git rev-parse"), "{missing:?}");
    assert_eq!((missing.fault.reason.as_str(), missing.fault.slower_path.as_str()), ("git", "the same command once git answers"));
    let head = Command::new("git").arg("-C").arg(&repo).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let head = String::from_utf8(head.stdout).unwrap();
    for (name, expected) in [(head.trim(), true), ("0000000000000000000000000000000000000000", false)] {
        assert_eq!(cjin_runner::commit_exists(&repo, name), Ok(expected), "{name}");
    }
    let broken = dir.path().join("broken");
    fs::create_dir(&broken).unwrap();
    assert!(Command::new("git").arg("-C").arg(&broken).arg("init").status().unwrap().success());
    fs::write(broken.join(".git/HEAD"), "garbage\n").unwrap();
    let fault = cjin_runner::commit_exists(&broken, head.trim()).unwrap_err();
    let cjin_runner::StepFault::Tool(fault) = fault else { panic!("unexpected {fault:?}") };
    assert_eq!(fault.fault.reason, "git");
    assert!(fault.cause.starts_with("git cat-file -e") && fault.cause.contains(": exited with "), "{fault:?}");
    let invalid = cjin_runner::is_ancestor(&broken, head.trim(), "HEAD").unwrap_err();
    let cjin_runner::StepFault::Tool(invalid) = invalid else { panic!("unexpected {invalid:?}") };
    assert_eq!(invalid.fault.reason, "git");
    assert!(invalid.cause.starts_with("git merge-base") && invalid.cause.contains(": exited with "), "{invalid:?}");
    let (hashed, _) = cjin_runner::git_call_met(&repo, &["hash-object", "--stdin"], Some(b"hello\n".to_vec())).unwrap();
    assert_eq!((hashed.status.code(), hashed.stdout), (Some(0), b"ce013625030ba8dba906f756967f9e9ca394464a\n".to_vec()));

    let git = dir.path().join("git");
    let _cleanup = KillSleeper(dir.path().join("pid"));
    fs::write(&git, "#!/bin/sh\necho $$ > \"${0%/*}/pid\"\nexec sleep 30\n").unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    let path = env::var_os("PATH").unwrap();
    env::set_var("PATH", env::join_paths(std::iter::once(dir.path().to_owned()).chain(env::split_paths(&path))).unwrap());
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(1));
    let bound = cjin_runner::commit_met(&repo, "HEAD").unwrap_err();
    let cjin_runner::StepFault::Run(cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Bound, bound)) = bound else { panic!("unexpected {bound:?}") };
    assert!(bound.starts_with("git rev-parse --verify --end-of-options HEAD^{commit} was stopped at the bound --within gave this invocation"), "{bound}");
    assert!(!bound.contains("tool fault"), "{bound}");
}
