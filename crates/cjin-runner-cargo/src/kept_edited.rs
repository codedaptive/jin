use cjin_execution::Refused;
use cjin_rows::Reason;
use cjin_runner::{RunError, TestRun};

pub(super) fn kept_edited(refused: Refused, names: &[&str], note: &dyn Fn(&str)) -> RunError {
    let RunError::Pending { tree_changed: true, fault, message, .. } = &refused.error else {
        return refused.into_error();
    };
    let failures = cjin_outcome::cargo_failures(&refused.output, names);
    if failures.iter().all(Option::is_none) {
        return refused.into_error();
    }
    if let Some(fault) = fault { note(fault); }
    let rows = refused.kept_rows();
    RunError::Partial(failures.into_iter().map(|failure| failure.map(|(outcome, output)| TestRun {
        reason: Some(Reason::Reported), outcome, output, why: message.clone(), duration_ms: 0,
        rows: rows.clone(), leftovers: vec![], input_gap: 0, group: None, untracked: vec![],
    })).collect())
}

#[cfg(test)]
#[path = "kept_edited_tests.rs"]
mod tests;
