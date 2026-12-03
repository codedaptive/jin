use receipts::{DurationWord as W, Durations, Receipt, Verdict as R};

use super::fixture_receipt::receipt;
use super::report_from_run;
use crate::report::{CheckReport, TestCounts, Verdict};

fn base() -> CheckReport {
    CheckReport { id: "unit".into(), kind: "test".into(), level: Some("unit".into()), ..CheckReport::default() }
}

/// What `receipt_report` takes from `fixture_receipt::receipt` with the given verdict.
fn from_receipt(verdict: R) -> CheckReport {
    CheckReport {
        verdict: Verdict::Receipt(verdict),
        receipt: Some("0123456789abcdef".into()),
        platform: Some("linux-x86_64".into()),
        covers: vec!["src".into()],
        tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
        ..base()
    }
}

/// A row: its name, the receipt's verdict and reason, wall seconds, its durations' wall word (None: an old receipt
/// with no durations), answered, receipt file, and the report.
type Row<'a> = (&'a str, R, &'a str, f64, Option<W>, bool, Option<&'a str>, CheckReport);

#[test]
fn report_from_run_adds_how_the_run_answered() {
    let file = "validation/jin/unit/0123456789abcdef.json";
    let rows: Vec<Row> = vec![
        (
            "a proven run that wrote its file",
            R::Proven,
            "",
            41.6,
            None,
            false,
            Some(file),
            CheckReport {
                receipt_file: Some(file.into()), ran_seconds: Some(42), ran_duration: Some(W::Measured),
                ..from_receipt(R::Proven)
            },
        ),
        (
            "an answer from a receipt: nothing ran",
            R::Proven,
            "",
            41.6,
            None,
            true,
            None,
            CheckReport { answered: true, ..from_receipt(R::Proven) },
        ),
        (
            "a failed build says why",
            R::Failed,
            "the build failed: error[E0425]: cannot find value `x` in this scope",
            2.4,
            None,
            false,
            Some(file),
            CheckReport {
                receipt_file: Some(file.into()), ran_seconds: Some(2), ran_duration: Some(W::Measured),
                reason: Some("the build failed: error[E0425]: cannot find value `x` in this scope".into()),
                ..from_receipt(R::Failed)
            },
        ),
        (
            "failed tests with no reason have none",
            R::Failed,
            "",
            2.4,
            None,
            false,
            Some(file),
            CheckReport {
                receipt_file: Some(file.into()), ran_seconds: Some(2), ran_duration: Some(W::Measured),
                ..from_receipt(R::Failed)
            },
        ),
        (
            "a broken run says why",
            R::Broken,
            "could not compile",
            2.5,
            None,
            false,
            None,
            CheckReport {
                ran_seconds: Some(3), ran_duration: Some(W::Measured), reason: Some("could not compile".into()),
                ..from_receipt(R::Broken)
            },
        ),
        (
            "a broken run with no reason has none",
            R::Broken,
            "",
            0.0,
            None,
            false,
            None,
            CheckReport { ran_seconds: Some(0), ran_duration: Some(W::Measured), ..from_receipt(R::Broken) },
        ),
        (
            "a missing tool is the reason and the tool to install",
            R::NotAvailable,
            "docker",
            0.0,
            None,
            false,
            None,
            CheckReport {
                ran_seconds: Some(0),
                ran_duration: Some(W::Measured),
                reason: Some("docker".into()),
                missing_tool: Some("docker".into()),
                ..from_receipt(R::NotAvailable)
            },
        ),
        (
            "a run whose wall was not observed has no seconds",
            R::Proven,
            "",
            0.0,
            Some(W::NotObserved),
            false,
            Some(file),
            CheckReport {
                receipt_file: Some(file.into()), ran_duration: Some(W::NotObserved), ..from_receipt(R::Proven)
            },
        ),
        (
            "a run whose wall is pending has no seconds",
            R::Proven,
            "",
            0.0,
            Some(W::Pending),
            false,
            Some(file),
            CheckReport { receipt_file: Some(file.into()), ran_duration: Some(W::Pending), ..from_receipt(R::Proven) },
        ),
        (
            "a run whose wall does not apply has no seconds",
            R::Proven,
            "",
            0.0,
            Some(W::NotApplicable),
            false,
            Some(file),
            CheckReport {
                receipt_file: Some(file.into()), ran_duration: Some(W::NotApplicable), ..from_receipt(R::Proven)
            },
        ),
        (
            "a run whose wall ends contradict has no seconds",
            R::Proven,
            "",
            0.0,
            Some(W::InvalidOrder),
            false,
            Some(file),
            CheckReport {
                receipt_file: Some(file.into()), ran_duration: Some(W::InvalidOrder), ..from_receipt(R::Proven)
            },
        ),
        (
            "an answer from a receipt with an unobserved wall: no time at all",
            R::Proven,
            "",
            0.0,
            Some(W::NotObserved),
            true,
            None,
            CheckReport { answered: true, ..from_receipt(R::Proven) },
        ),
    ];
    for (name, verdict, reason, wall, wall_word, answered, receipt_file, expected) in rows {
        let durations = wall_word.map(|wall| Durations { wall, cpu: W::Measured, build: W::NotApplicable });
        let receipt = Receipt { durations, ..receipt(verdict, reason, wall, 5) };
        let got = report_from_run(base(), &receipt, answered, receipt_file.map(String::from));
        assert_eq!(got, expected, "{name}");
    }
}

#[test]
fn report_from_run_carries_a_flaky_runs_reason_only_where_flaky_is_no_pass() {
    let why = "a::t failed, then passed when run again";
    // Each row: name, whether flaky counts for the check, the reason expected.
    let rows = [("flaky does not count", false, Some(why)), ("flaky counts", true, None)];
    for (name, flaky_counts, reason) in rows {
        let receipt = receipt(R::Flaky, why, 2.4, 5);
        let got = report_from_run(CheckReport { flaky_counts, ..base() }, &receipt, false, None);
        let expected = CheckReport {
            ran_seconds: Some(2),
            ran_duration: Some(W::Measured),
            reason: reason.map(String::from),
            flaky_counts,
            ..from_receipt(R::Flaky)
        };
        assert_eq!(got, expected, "{name}");
    }
}
