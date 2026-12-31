// codechi:test zut
#![cfg(unix)]
use super::exit_fault;
use crate::{GitRun, MetFault};
use std::os::unix::process::ExitStatusExt;

#[test]
fn exit_fault_names_the_exit_and_the_last_stderr_line() {
    for (row, raw, stderr, expected) in [
        ("with stderr", 128 << 8, "warning: x\nfatal: bad revision\n\n", "git rev-parse x: exited with 128: fatal: bad revision"),
        ("silent", 2 << 8, "", "git rev-parse x: exited with 2"),
    ] {
        let run = GitRun { status: ExitStatusExt::from_raw(raw), stdout: Vec::new(), stderr: stderr.as_bytes().to_vec() };
        let met = std::time::Instant::now();
        assert_eq!(exit_fault(&["rev-parse", "x"], &run, met), MetFault {
            met, cause: expected.into(), fault: cjin_cases::ToolFault::new("git", "the same command once git answers"),
        }, "{row}");
    }
}
