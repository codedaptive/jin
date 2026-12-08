//! receipt_report: one check's report as a receipt answers it.
use receipts::Receipt;

use super::tests_not_counted;
use crate::report::{CheckReport, FailingTest, TestCounts, Verdict};

/// `base` with the receipt's verdict, id, platform, covered paths, test counts, failing tests, flaky tests (failed,
/// then passed on the rerun) and the tests that went missing since the earlier list; every other field of `base` is
/// kept. A receipt whose tests were not counted (`tests_not_counted`) gets no counts and `not_counted`; a `measure`
/// receipt gets no counts, since a measure shows its numbers and never a tests count of 0 (spec s7).
pub fn receipt_report(base: CheckReport, receipt: &Receipt) -> CheckReport {
    let tests = &receipt.tests;
    let not_counted = tests_not_counted(receipt);
    let counted = !not_counted && receipt.check.kind != "measure";
    CheckReport {
        verdict: Verdict::Receipt(receipt.outcome.verdict),
        receipt: Some(receipt.id.clone()),
        platform: Some(receipt.platform.clone()),
        covers: receipt.code.paths.clone(),
        tests: counted.then_some(TestCounts { passed: tests.passed, failed: tests.failed, skipped: tests.skipped }),
        not_counted,
        failures: report_tests(&tests.failures),
        flaky: report_tests(&receipt.flaky),
        gone: tests.missing.clone(),
        ..base
    }
}

fn report_tests(tests: &[receipts::FailingTest]) -> Vec<FailingTest> {
    tests
        .iter()
        .map(|t| FailingTest { name: t.name.clone(), place: t.place.clone(), message: t.message.clone() })
        .collect()
}
