use super::Reports;
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};

pub(crate) fn unscanned(cases: &[&TestCase], early: &Reports, run: &TestRun, error: &str) -> Option<RunError> {
    let RunError::Partial(kept) = super::early(cases, early)? else { return None };
    let note = format!("\n\nJin: {error}, so this result keeps only the inputs the tracer saw, without pytest's own records of them.");
    Some(RunError::Partial(kept.into_iter().map(|kept| kept.map(|test| TestRun {
        why: if test.why.is_empty() { test.why } else { format!("{}{note}", test.why) },
        output: format!("{}{note}", test.output),
        duration_ms: if cases.len() == 1 { run.duration_ms } else { test.duration_ms },
        rows: run.rows.clone(),
        group: run.group.clone(),
        leftovers: run.leftovers.clone(),
        ..test
    })).collect()))
}
