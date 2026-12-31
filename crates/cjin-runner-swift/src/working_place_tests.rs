use super::eligible;

#[test]
fn build_requires_an_ignored_path_without_links() {
    for (parent, child, ignored, allowed) in [
        (false, false, true, true),
        (true, false, true, false),
        (false, true, true, false),
        (false, false, false, false),
    ] {
        assert_eq!(eligible(parent, child, ignored).is_ok(), allowed, "{parent} {child} {ignored}");
    }
}

#[test]
fn fallback_keeps_the_git_fault_and_its_moment_apart_from_the_note() {
    let faults = cjin_runner::BoundFaults::default();
    let met = cjin_runner::MetFault {
        met: std::time::Instant::now(),
        fault: cjin_cases::ToolFault::new("git", "the same command once git answers"),
        cause: "git rev-parse --git-dir: exited with 128".into(),
    };
    let package = cjin_runner::MetFault {
        met: met.met,
        fault: cjin_cases::ToolFault::new("package", "retry the package"),
        cause: "package fault".into(),
    };
    faults.record("pkg", package.clone());
    let note = super::fallback_reason(cjin_runner::StepFault::Tool(met.clone()), &faults).unwrap();
    assert_eq!(note, "git rev-parse --git-dir: exited with 128");
    assert_eq!(cjin_runner::BoundFaults::drain_together(&[&faults]), vec![package, met]);
}

#[test]
fn git_directory_retains_the_answer_moment_for_invalid_utf8() {
    let met = std::time::Instant::now();
    assert_eq!(super::git_directory(b".git\r\n", met), Ok(".git"));
    let fault = super::git_directory(b"bad\xff", met).unwrap_err();
    assert_eq!(fault.met, met);
    assert_eq!(fault.fault.reason, "internal");
    assert!(fault.cause.contains("git rev-parse --git-dir"));
}

#[cfg(any(unix, windows))]
#[test]
fn check_ignore_distinguishes_a_git_failure_from_a_visible_path() {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;
    let args = ["check-ignore", "-q", "--", ".build/path"];
    let met = std::time::Instant::now();
    for (code, expected) in [
        (0, Ok(true)), (1, Ok(false)),
        (128, Err(cjin_runner::StepFault::Tool(cjin_runner::MetFault {
            met,
            fault: cjin_cases::ToolFault::new("git", "the same command once git answers"),
            cause: "git check-ignore -q -- .build/path: exited with 128: bad repository".into(),
        }))),
    ] {
        let run = cjin_runner::GitRun {
            #[cfg(unix)]
            status: ExitStatusExt::from_raw(code << 8),
            #[cfg(windows)]
            status: ExitStatusExt::from_raw(code),
            stdout: vec![], stderr: b"bad repository\n".to_vec(),
        };
        assert_eq!(super::ignore_answer(&args, &run, met), expected, "{code}");
    }
}
