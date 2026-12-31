use cjin_cases::{TestCase, TestKind};
use cjin_tracer::Traced;

pub(crate) fn missing_test(case: &TestCase, run: &Traced, outcome: &str) -> bool {
    if outcome != "error" {
        return false;
    }
    match (&case.kind, run.code) {
        (TestKind::Cargo { .. }, Some(0)) => run.output.lines().any(|l| l == "running 0 tests"),
        (TestKind::Pytest { .. }, Some(4)) => run.output.contains("ERROR: not found:")
            || run.output.contains("ERROR: file or directory not found:"),
        (TestKind::Pytest { .. }, Some(5)) => run.output.lines().rev().find(|l| l.contains(" in "))
            .is_some_and(|l| l.contains(" deselected") && !l.contains("skipped") && !l.contains("error")),
        _ => false,
    }
}

#[cfg(test)]
#[path = "missing_test_tests.rs"]
mod tests;
