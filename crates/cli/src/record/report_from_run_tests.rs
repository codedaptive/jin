use receipts::Verdict as R;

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

/// A row: its name, the receipt's verdict and reason, wall seconds, answered, receipt file, and the report.
type Row<'a> = (&'a str, R, &'a str, f64, bool, Option<&'a str>, CheckReport);

#[test]
fn report_from_run_adds_how_the_run_answered() {
    let file = "validation/tensile/unit/0123456789abcdef.json";
    let rows: Vec<Row> = vec![
        (
            "a proven run that wrote its file",
            R::Proven,
            "",
            41.6,
            false,
            Some(file),
            CheckReport { receipt_file: Some(file.into()), ran_seconds: Some(42), ..from_receipt(R::Proven) },
        ),
        (
            "an answer from a receipt: nothing ran",
            R::Proven,
            "",
            41.6,
            true,
            None,
            CheckReport { answered: true, ..from_receipt(R::Proven) },
        ),
        (
            "a failed build says why",
            R::Failed,
            "the build failed: error[E0425]: cannot find value `x` in this scope",
            2.4,
            false,
            Some(file),
            CheckReport {
                receipt_file: Some(file.into()), ran_seconds: Some(2),
                reason: Some("the build failed: error[E0425]: cannot find value `x` in this scope".into()),
                ..from_receipt(R::Failed)
            },
        ),
        (
            "failed tests with no reason have none",
            R::Failed,
            "",
            2.4,
            false,
            Some(file),
            CheckReport { receipt_file: Some(file.into()), ran_seconds: Some(2), ..from_receipt(R::Failed) },
        ),
        (
            "a broken run says why",
            R::Broken,
            "could not compile",
            2.5,
            false,
            None,
            CheckReport { ran_seconds: Some(3), reason: Some("could not compile".into()), ..from_receipt(R::Broken) },
        ),
        (
            "a broken run with no reason has none",
            R::Broken,
            "",
            0.0,
            false,
            None,
            CheckReport { ran_seconds: Some(0), ..from_receipt(R::Broken) },
        ),
        (
            "a missing tool is the reason and the tool to install",
            R::NotAvailable,
            "docker",
            0.0,
            false,
            None,
            CheckReport {
                ran_seconds: Some(0),
                reason: Some("docker".into()),
                missing_tool: Some("docker".into()),
                ..from_receipt(R::NotAvailable)
            },
        ),
    ];
    for (name, verdict, reason, wall, answered, receipt_file, expected) in rows {
        let got = report_from_run(base(), &receipt(verdict, reason, wall, 5), answered, receipt_file.map(String::from));
        assert_eq!(got, expected, "{name}");
    }
}
