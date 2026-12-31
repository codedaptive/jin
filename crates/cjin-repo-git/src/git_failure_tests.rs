// codechi:test zut
mod git_failure {
    use crate::git_failure::git_failure;
    use cjin_runner::{GitRun, RunFault::{Failed, Stopped}, StopKind::{Bound, Ended}};
    use std::process::ExitStatus;

    fn status(code: i32) -> ExitStatus {
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            ExitStatus::from_raw(code << 8)
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::ExitStatusExt;
            ExitStatus::from_raw(code as u32)
        }
    }

    #[test]
    fn a_stop_overrides_success_and_failure() {
        let told = "git ls-tree was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
        let bound = "git ls-tree was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
        for (stop, code, stderr, expected) in [
            (None, 0, "bad\n", None),
            (None, 128, "bad\n", Some(Failed("git ls-tree: bad".into()))),
            (Some(Ended), 0, "bad\n", Some(Stopped(Ended, told.into()))),
            (Some(Ended), 128, "bad\n", Some(Stopped(Ended, told.into()))),
            (Some(Bound), 0, "bad\n", Some(Stopped(Bound, bound.into()))),
            (None, 128, "x because Jin was told to stop", Some(Failed("git ls-tree: x because Jin was told to stop".into()))),
        ] {
            let run = GitRun { status: status(code), stdout: Vec::new(), stderr: stderr.as_bytes().to_vec() };
            assert_eq!(git_failure("git ls-tree", stop, &run), expected, "stop={stop:?}, code={code}, stderr={stderr}");
        }
    }
}
