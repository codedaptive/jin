// codechi:test zut
mod git_failure {
    use crate::git_failure::git_failure;
    use cjin_runner::GitRun;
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
        for (stopped, code, expected) in [
            (false, 0, None),
            (false, 128, Some("git ls-tree: bad")),
            (true, 0, Some(told)),
            (true, 128, Some(told)),
        ] {
            let run = GitRun { status: status(code), stdout: Vec::new(), stderr: b"bad\n".to_vec() };
            assert_eq!(git_failure("git ls-tree", &["ls-tree"], stopped, &run).as_deref(), expected, "stopped={stopped}, code={code}");
        }
    }
}
