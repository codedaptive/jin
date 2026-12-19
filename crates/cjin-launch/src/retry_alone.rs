use super::{stops, Attempt};
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};

pub(super) fn retry_alone(unit: &[&TestCase], results: &mut [Option<Attempt>], permit: &(impl Fn(&[&TestCase]) -> bool + Sync), stop: &(impl Fn() + Sync),
    attempt: &(impl Fn(&[&TestCase]) -> Option<Result<Vec<TestRun>, RunError>> + Sync)) {
    for (at, case) in unit.iter().enumerate() {
        if results[at].is_some() {
            continue;
        }
        if !permit(std::slice::from_ref(case)) {
            stop();
            return;
        }
        let Some(outcome) = attempt(std::slice::from_ref(case)) else { return };
        let outcome = match outcome {
            Ok(mut runs) if runs.len() == 1 => Ok(runs.remove(0)),
            Err(RunError::Partial(mut kept)) if kept.len() == 1 => kept.remove(0).ok_or_else(|| RunError::unknown(&case.id)),
            Err(RunError::Bounded { message, mut kept }) => {
                let outcome = kept.pop().flatten().ok_or(RunError::Bounded { message, kept: Vec::new() });
                results[at] = Some(outcome);
                stop();
                return;
            }
            Ok(_) | Err(RunError::Partial(_)) => Err(RunError::unknown(&case.id)),
            Err(error) => Err(error),
        };
        let abort = outcome.as_ref().is_err_and(stops);
        results[at] = Some(outcome);
        if abort {
            return;
        }
    }
}
