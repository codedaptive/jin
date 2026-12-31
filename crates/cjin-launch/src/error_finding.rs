use super::{Finding, Launch, TestCase, TestRun};

pub(super) fn error_finding<'a>(launch: &Launch, case: &'a TestCase, run: &TestRun) -> Option<Finding<'a>> {
    (run.outcome == "error").then(|| Finding::Event {
        kind: "error", test: &case.id, files: vec![launch.file(case)], message: format!("{}: {}", case.id, run.why),
    })
}

#[cfg(test)]
#[path = "error_finding_tests.rs"]
mod tests;
