use super::Reports;
use cjin_cases::TestCase;
use cjin_runner::{Ending, RunError, TestRun};

pub(crate) fn unscanned(cases: &[&TestCase], early: &Reports, run: &TestRun, error: &str) -> Option<RunError> {
    let Some(RunError { ending: Ending::Partial, kept, .. }) = super::early(cases, early, run) else {
        return run.fault.clone().map(|fault| RunError::unfinished(fault, vec![None; cases.len()]));
    };
    let note = format!("\n\nJin: {error}, so this result keeps only the inputs the tracer saw, without pytest's own records of them.");
    let file_duration_ms = cjin_runner::unowned_ms(run.duration_ms, kept.iter().flatten().map(|test| test.duration_ms));
    let kept = kept.into_iter().map(|kept| kept.map(|test| TestRun {
        why: if test.why.is_empty() { test.why } else { format!("{}{note}", test.why) },
        output: format!("{}{note}", test.output),
        file_duration_ms,
        rows: run.rows.clone(),
        group: run.group.clone(),
        leftovers: run.leftovers.clone(),
        ..test
    })).collect();
    Some(match run.fault.clone() {
        Some(fault) => RunError::unfinished(fault, kept),
        None => RunError::from(Ending::Partial).with_kept(kept),
    })
}

#[cfg(test)]
#[path = "unscanned_tests.rs"]
mod tests;
