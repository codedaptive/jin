use receipts::{Outcome, Verdict};

use super::command_verdict;
use crate::text::RunLog;

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

#[test]
fn exit_zero_is_proven() {
    assert_eq!(command_verdict(Some(0), &RunLog::text("all good\n"), &[]), outcome(Verdict::Proven, "", Some(0)));
}

#[test]
fn a_non_zero_exit_is_failed() {
    assert_eq!(
        command_verdict(Some(1), &RunLog::text("error[E0308]: mismatched types\n"), &[]),
        outcome(Verdict::Failed, "", Some(1))
    );
    assert_eq!(command_verdict(Some(101), &RunLog::text(""), &[]), outcome(Verdict::Failed, "", Some(101)));
    assert_eq!(command_verdict(Some(-1), &RunLog::text(""), &[]), outcome(Verdict::Failed, "", Some(-1)));
}

#[test]
fn a_run_killed_by_a_signal_is_broken() {
    assert_eq!(
        command_verdict(None, &RunLog::text("partial output\n"), &[]),
        outcome(Verdict::Broken, "the run was killed by a signal", None)
    );
}

#[test]
fn a_broken_when_phrase_is_broken_even_on_exit_zero() {
    let broken_when = vec!["could not reach the registry".to_string()];
    assert_eq!(
        command_verdict(
            Some(0),
            &RunLog::text("step 1 done\n  warning: could not reach the registry\n"),
            &broken_when
        ),
        outcome(Verdict::Broken, "warning: could not reach the registry", Some(0))
    );
}

#[test]
fn a_broken_when_phrase_outranks_a_failure_and_a_signal() {
    let broken_when = vec!["out of memory".to_string()];
    assert_eq!(
        command_verdict(Some(2), &RunLog::text("fatal: Out of memory\n"), &broken_when),
        outcome(Verdict::Broken, "fatal: Out of memory", Some(2))
    );
    assert_eq!(
        command_verdict(None, &RunLog::text("fatal: Out of memory\n"), &broken_when),
        outcome(Verdict::Broken, "fatal: Out of memory", None)
    );
}

#[test]
fn a_full_disk_line_breaks_a_command_whatever_its_exit() {
    // (case, output, the broken reason)
    let lines: [(&str, &str, &str); 5] = [
        (
            "no space left",
            "step 1 done\n   error: failed to write target/x: No space left on device (os error 28)\n",
            "error: failed to write target/x: No space left on device (os error 28)",
        ),
        (
            "not enough space on Windows",
            "step 1 done\n  Error: There is not enough space on the disk. (os error 112)\n",
            "Error: There is not enough space on the disk. (os error 112)",
        ),
        (
            "disk quota",
            "step 1 done\n    OSError: [Errno 122] Disk quota exceeded\n",
            "OSError: [Errno 122] Disk quota exceeded",
        ),
        ("disc quota on macOS", "step 1 done\n write /tmp/x: Disc quota exceeded\n", "write /tmp/x: Disc quota exceeded"),
        (
            "storage quota on Windows",
            "step 1 done\n  Error: The requested file operation failed because the storage quota was exceeded. (os error 1295)\n",
            "Error: The requested file operation failed because the storage quota was exceeded. (os error 1295)",
        ),
    ];
    for (case, output, reason) in lines {
        for exit_code in [Some(0), Some(1)] {
            assert_eq!(
                command_verdict(exit_code, &RunLog::text(output), &[]),
                outcome(Verdict::Broken, reason, exit_code),
                "{case}, exit {exit_code:?}"
            );
        }
    }
}
