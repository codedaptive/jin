use procio::Outcome as ProcOutcome;
use receipts::{Outcome, Verdict};

use super::outcome_verdict::outcome_verdict;

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

/// The look at the program's path, for a case that must never take it.
fn no_look() -> bool {
    panic!("the look is only for an inside program not installed")
}

/// The run's broken line, for a case that must never ask for it.
fn no_line() -> Option<String> {
    panic!("the broken line is only for a run that hung, passed its limit or was killed")
}

#[test]
fn an_exited_run_no_reader_read_is_broken_with_its_code() {
    assert_eq!(
        outcome_verdict(&ProcOutcome::Exited { code: 0 }, "cargo", true, &no_look, &no_line),
        outcome(Verdict::Broken, "the run exited with code 0 but no reader read it", Some(0))
    );
    assert_eq!(
        outcome_verdict(&ProcOutcome::Exited { code: 101 }, "cargo", true, &no_look, &no_line),
        outcome(Verdict::Broken, "the run exited with code 101 but no reader read it", Some(101))
    );
}

/// A row of `a_run_that_did_not_finish_is_hung_or_killed_unless_it_printed_a_broken_line`: label, how it ended, the
/// line it printed that says it broke, the outcome wanted.
type EndRow = (&'static str, ProcOutcome, Option<&'static str>, Outcome);

#[test]
fn a_run_that_did_not_finish_is_hung_or_killed_unless_it_printed_a_broken_line() {
    let disk = "write /tmp/x: No space left on device";
    let rows: [EndRow; 6] = [
        (
            "hung",
            ProcOutcome::Hung,
            None,
            outcome(Verdict::Hung, "no output and almost no CPU for a whole hang window", None),
        ),
        ("hung, full disk", ProcOutcome::Hung, Some(disk), outcome(Verdict::Broken, disk, None)),
        ("over limit", ProcOutcome::OverLimit, None, outcome(Verdict::Hung, "the run passed the check's limit", None)),
        ("over limit, full disk", ProcOutcome::OverLimit, Some(disk), outcome(Verdict::Broken, disk, None)),
        (
            "killed",
            ProcOutcome::KilledByOther { signal: 9 },
            None,
            outcome(Verdict::Broken, "the run was killed by signal 9, which ccjin did not send", None),
        ),
        (
            "killed, full disk",
            ProcOutcome::KilledByOther { signal: 9 },
            Some(disk),
            outcome(Verdict::Broken, disk, None),
        ),
    ];
    for (label, end, line, want) in rows {
        let broken = || line.map(str::to_string);
        assert_eq!(outcome_verdict(&end, "cargo", true, &no_look, &broken), want, "{label}");
    }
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
            no_look,
            outcome(Verdict::NotAvailable, "/opt/tools/run.sh", None),
        ),
        (
            "bare name",
            "cargo",
            false,
            no_look,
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
        assert_eq!(outcome_verdict(&ProcOutcome::NotInstalled, program, inside, &present, &no_line), want, "{label}");
    }
}

#[test]
fn a_program_that_could_not_start_is_broken_with_the_reason() {
    assert_eq!(
        outcome_verdict(
            &ProcOutcome::CouldNotStart { reason: "permission denied".to_string() },
            "make",
            true,
            &no_look,
            &no_line,
        ),
        outcome(Verdict::Broken, "the run could not start: permission denied", None)
    );
}
