use cjin_cases::{TestCase, TestKind};
use cjin_tracer::Traced;

pub(crate) fn missing_file(case: &TestCase, run: &Traced, outcome: &str) -> Option<String> {
    match (&case.kind, run.code, outcome) {
        (TestKind::Pytest { .. }, Some(4), "error") if run.output.contains("ERROR: file or directory not found:") => Some(case.file()),
        _ => None,
    }
}

#[cfg(test)]
#[path = "missing_file_tests.rs"]
mod tests;
