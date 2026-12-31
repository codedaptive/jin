// codechi:test zit
#![cfg(unix)]

use std::{env, fs, os::unix::fs::PermissionsExt};

#[test]
fn git_environment_is_noninteractive_and_disables_lazy_fetch() {
    let dir = tempfile::tempdir().unwrap();
    let git = dir.path().join("git");
    fs::write(&git, "#!/bin/sh\nprintf '%s %s %s' \"$LC_ALL\" \"$GIT_TERMINAL_PROMPT\" \"$GIT_NO_LAZY_FETCH\"\n").unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    let path = env::var_os("PATH").unwrap();
    unsafe {
        env::set_var("PATH", env::join_paths(std::iter::once(dir.path().to_owned()).chain(env::split_paths(&path))).unwrap());
        env::set_var("LC_ALL", "POSIX");
        env::set_var("GIT_TERMINAL_PROMPT", "1");
        env::set_var("GIT_NO_LAZY_FETCH", "0");
    }
    let (run, _) = cjin_runner::git_call_met(dir.path(), &["status"], None).unwrap();
    assert_eq!(String::from_utf8(run.stdout).unwrap(), "C 0 1");
}
