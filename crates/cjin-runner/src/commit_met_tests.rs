#![cfg(any(unix, windows))]
use super::*;
use crate::MetFault;
use cjin_cases::ToolFault;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;

#[test]
fn commit_result_keeps_the_exit_separate_from_the_fault_line() {
    let met = Instant::now();
    let args = ["rev-parse", "--verify", "--end-of-options", "HEAD^{commit}"];
    let run = |code, stderr: &str| Ok((GitRun {
        #[cfg(unix)]
        status: ExitStatusExt::from_raw(code << 8),
        #[cfg(windows)]
        status: ExitStatusExt::from_raw(code),
        stdout: b"abc123\n".to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    }, met));
    let started = met.checked_sub(std::time::Duration::from_nanos(1)).unwrap();
    for (row, result, expected) in [
        ("resolved", run(0, ""), Ok("abc123".to_owned())),
        ("call failed", Err(StepFault::Tool(crate::git_fault::git_fault(&args, started, "could not start: missing"))),
            Err(StepFault::Tool(MetFault {
                met: started,
                fault: ToolFault::new("git", "the same command once git answers"),
                cause: "git rev-parse --verify --end-of-options HEAD^{commit}: could not start: missing".into(),
            }))),
        ("exit", run(128, "warning\nfatal: bad revision\n\n"), Err(StepFault::Tool(MetFault {
            met,
            fault: ToolFault::new("git", "the same command once git answers"),
            cause: "git rev-parse --verify --end-of-options HEAD^{commit}: exited with 128: fatal: bad revision".into(),
        }))),
    ] {
        assert_eq!(commit_result(&args, result), expected, "{row}");
    }
}
