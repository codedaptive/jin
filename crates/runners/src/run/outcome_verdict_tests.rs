use procio::Outcome as ProcOutcome;
use receipts::{Outcome, Verdict};

use super::outcome_verdict::outcome_verdict;

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

#[test]
fn an_exited_run_no_reader_read_is_broken_with_its_code() {
    assert_eq!(
        outcome_verdict(&ProcOutcome::Exited { code: 0 }, "cargo", true, &|| panic!("the look is only for an inside program not installed")),
        outcome(Verdict::Broken, "the run exited with code 0 but no reader read it", Some(0))
    );
    assert_eq!(
        outcome_verdict(&ProcOutcome::Exited { code: 101 }, "cargo", true, &|| panic!("the look is only for an inside program not installed")),
        outcome(Verdict::Broken, "the run exited with code 101 but no reader read it", Some(101))
    );
}

#[test]
fn a_hang_is_hung_naming_the_window() {
    assert_eq!(
        outcome_verdict(&ProcOutcome::Hung, "cargo", true, &|| panic!("the look is only for an inside program not installed")),
        outcome(Verdict::Hung, "no output and almost no CPU for a whole hang window", None)
    );
}

#[test]
fn over_the_limit_is_hung_naming_the_limit() {
    assert_eq!(
        outcome_verdict(&ProcOutcome::OverLimit, "cargo", true, &|| panic!("the look is only for an inside program not installed")),
        outcome(Verdict::Hung, "the run passed the check's limit", None)
    );
}

#[test]
fn a_signal_from_elsewhere_is_broken_naming_the_signal() {
    assert_eq!(
        outcome_verdict(&ProcOutcome::KilledByOther { signal: 9 }, "cargo", true, &|| panic!("the look is only for an inside program not installed")),
        outcome(Verdict::Broken, "the run was killed by signal 9, which ccjin did not send", None)
    );
}

/// A row: label, program, whether it is inside the repository, the look at its path, the outcome wanted.
type Row = (&'static str, &'static str, bool, fn() -> bool, Outcome);

#[test]
fn a_program_not_installed_is_not_available_outside_the_repository_and_broken_inside() {
    let rows: [Row; 4] = [
        (
            "not inside",
            "/opt/tools/run.sh",
            false,
            || panic!("the look is only for an inside program not installed"),
            outcome(Verdict::NotAvailable, "/opt/tools/run.sh", None),
        ),
        (
            "bare name",
            "cargo",
            false,
            || panic!("the look is only for an inside program not installed"),
            outcome(Verdict::NotAvailable, "cargo", None),
        ),
        (
            "inside and absent",
            "./scripts/x.sh",
            true,
            || false,
            outcome(Verdict::Broken, "./scripts/x.sh is in the repository but missing", None),
        ),
        (
            "inside and present",
            "./scripts/x.sh",
            true,
            || true,
            outcome(
                Verdict::Broken,
                "./scripts/x.sh is in the repository but cannot be executed: its interpreter is missing",
                None,
            ),
        ),
    ];
    for (label, program, inside, present, want) in rows {
        assert_eq!(outcome_verdict(&ProcOutcome::NotInstalled, program, inside, &present), want, "{label}");
    }
}

#[test]
fn a_program_that_could_not_start_is_broken_with_the_reason() {
    assert_eq!(
        outcome_verdict(
            &ProcOutcome::CouldNotStart { reason: "permission denied".to_string() },
            "make",
            true,
            &|| panic!("the look is only for an inside program not installed"),
        ),
        outcome(Verdict::Broken, "the run could not start: permission denied", None)
    );
}
