// codechi:test zut
use crate::failure_reason::failure_reason;
use cjin_runner::GitRun;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;
use std::process::ExitStatus;

#[test]
fn reports_the_git_failure() {
    #[cfg(unix)]
    let exit = |code: i32| ExitStatus::from_raw(code << 8);
    #[cfg(windows)]
    let exit = ExitStatus::from_raw;
    let args: &[&str] = &["rev-parse", "HEAD"];
    for (status, args, stderr, expected) in [
        (exit(1), args, " bad revision\n", "bad revision"),
        (exit(128), args, "fatal: NOT a Git repository\n", "not a working copy"),
        (exit(128), args, "fatal: bad object\n", "fatal: bad object"),
        (exit(1), args, "failed: https://user:pw@host/x", "failed: https://***@host/x"),
        #[cfg(unix)]
        (ExitStatus::from_raw(9), args, "bad\n", "bad; git rev-parse HEAD was stopped by signal 9"),
        #[cfg(unix)]
        (ExitStatus::from_raw(15), args, "", "git rev-parse HEAD was stopped by signal 15"),
        #[cfg(unix)]
        (ExitStatus::from_raw(2), &["fetch", "https://user:pw@host/x"], "",
            "git fetch https://***@host/x was stopped by signal 2"),
    ] {
        let run = GitRun { status, stdout: Vec::new(), stderr: stderr.as_bytes().to_vec() };
        assert_eq!(failure_reason(args, &run), expected, "{status}: {stderr}");
    }
}
