// codechi:test zit
#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};

struct KillHolders(PathBuf);

impl Drop for KillHolders {
    fn drop(&mut self) {
        if let Ok(pids) = fs::read_to_string(&self.0) {
            for pid in pids.lines() {
                let _ = Command::new("/bin/kill").arg(pid).output();
            }
        }
    }
}

#[test]
fn git_calls_report_held_output() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    fs::create_dir(&repo).unwrap();
    let git = Command::new("sh").args(["-c", "command -v git"]).output().unwrap();
    assert!(git.status.success());
    let git = String::from_utf8(git.stdout).unwrap().trim().to_owned();
    assert!(std::path::Path::new(&git).is_absolute());
    for args in [
        vec!["init"],
        vec!["config", "user.name", "Test User"],
        vec!["config", "user.email", "test@example.invalid"],
        vec!["commit", "--allow-empty", "-m", "initial"],
    ] {
        let out = Command::new(&git).env("GIT_CONFIG_GLOBAL", "/dev/null").arg("-C").arg(&repo).args(args).output();
        assert!(out.unwrap().status.success());
    }
    let head = Command::new(&git).arg("-C").arg(&repo).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let sha = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    let shim = dir.path().join("shim");
    fs::create_dir(&shim).unwrap();
    let pidfile = dir.path().join("pids");
    let _cleanup = KillHolders(pidfile.clone());
    let quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let script = format!("#!/bin/sh\nsleep 30 <&0 &\necho $! >> {}\nexec {} \"$@\"\n", quote(pidfile.to_str().unwrap()), quote(&git));
    let shim_git = shim.join("git");
    fs::write(&shim_git, script).unwrap();
    fs::set_permissions(&shim_git, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    std::env::set_var("PATH", std::env::join_paths(std::iter::once(shim).chain(std::env::split_paths(&path))).unwrap());

    assert_eq!(cjin_runner::commit_exists(&repo, &sha), Ok(true));
    let (head, _) = cjin_runner::git_call_met(&repo, &["rev-parse", "HEAD"], None).unwrap();
    assert!(head.status.success());
    assert_eq!(String::from_utf8(head.stdout).unwrap().trim(), sha);
    assert_eq!(cjin_runner::is_ancestor(&repo, &sha, &sha), Ok(true));
    let mut pids: Vec<u32> = fs::read_to_string(&pidfile).unwrap().lines().map(|p| p.parse().unwrap()).collect();
    pids.sort_unstable();
    let [a, b, c] = pids.as_slice() else { panic!("expected three holder pids, got {pids:?}") };
    assert_eq!(cjin_runner::take_held_open_line(), Some(format!(
        "git exited with its output held open by processes it left (sleep, pid {a}; sleep, pid {b}; sleep, pid {c}); what came later was not read"
    )));

    let err = cjin_runner::git_call_met(&repo, &["rev-parse", "HEAD"], Some(vec![b'x'; 1 << 20])).unwrap_err();
    let cjin_runner::StepFault::Tool(met) = err else { panic!("unexpected {err:?}") };
    assert_eq!(met.cause, "git rev-parse HEAD: ended without reading all the input it was given");
    assert_eq!(met.fault.reason, "git");
    assert_eq!(met.fault.slower_path, "the same command once git answers");
    let c: u32 = fs::read_to_string(&pidfile).unwrap().lines().nth(3).unwrap().parse().unwrap();
    assert_eq!(cjin_runner::take_held_open_line(), Some(format!(
        "git exited with its output held open by a process it left (sleep, pid {c}); what came later was not read"
    )));
}
