#![cfg(any(unix, windows))]
use super::*;
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;

#[test]
fn unread_input_is_a_git_fault_even_on_success() {
    let met = Instant::now();
    let run = || GitRun { status: ExitStatusExt::from_raw(0), stdout: vec![], stderr: vec![] };
    let args = ["hash-object", "--stdin"];
    assert_eq!(finish(&args, met, true, run()).unwrap().1, met);
    let error = finish(&args, met, false, run()).unwrap_err();
    assert_eq!(error, StepFault::Tool(crate::MetFault {
        met,
        fault: cjin_cases::ToolFault::new("git", "the same command once git answers"),
        cause: "git hash-object --stdin: ended without reading all the input it was given".into(),
    }));
}
