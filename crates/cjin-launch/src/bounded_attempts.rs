use super::Attempt;
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};

pub(super) fn bounded(unit: &[&TestCase], message: String, kept: Vec<Option<TestRun>>) -> Vec<Option<Attempt>> {
    let stopped = || Some(Err(RunError::Bounded { message: message.clone(), kept: Vec::new() }));
    (0..unit.len()).map(|at| match kept.get(at).cloned().flatten() {
        Some(run) => Some(Ok(run)),
        None => stopped(),
    }).collect()
}
