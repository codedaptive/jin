//! receipt_report: one check's report as a receipt answers it.
use receipts::Receipt;

use super::report_verdict;
use crate::report::{CheckReport, FailingTest, TestCounts};

/// `base` with the receipt's verdict, id, platform, covered paths, test counts, failing tests and the tests that
/// went missing since the earlier list; every other field of `base` is kept.
pub fn receipt_report(base: CheckReport, receipt: &Receipt) -> CheckReport {
    let tests = &receipt.tests;
    CheckReport {
        verdict: report_verdict(receipt.outcome.verdict),
        receipt: Some(receipt.id.clone()),
        platform: Some(receipt.platform.clone()),
        covers: receipt.code.paths.clone(),
        tests: Some(TestCounts { passed: tests.passed, failed: tests.failed, skipped: tests.skipped }),
        failures: tests
            .failures
            .iter()
            .map(|failure| FailingTest {
                name: failure.name.clone(),
                place: failure.place.clone(),
                message: failure.message.clone(),
            })
            .collect(),
        gone: tests.missing.clone(),
        ..base
    }
}
