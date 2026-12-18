use cjin_runner::{RunError, TestRun};
use std::ops::Range;

type Part = (Range<usize>, Result<Vec<TestRun>, RunError>);

pub(crate) fn merge_runs(total: usize, parts: Vec<Part>) -> Result<Vec<TestRun>, RunError> {
    let mut results = Vec::with_capacity(total);
    for (range, part) in parts {
        let (message, kept) = match part {
            Ok(runs) => {
                results.extend(runs);
                continue;
            }
            Err(RunError::Partial(kept)) => (None, kept),
            Err(RunError::Bounded { message, kept }) => (Some(message), kept),
            Err(RunError::Pending { .. } | RunError::Fatal(_) | RunError::Learned(_)) if !results.is_empty() => (None, Vec::new()),
            Err(error) => return Err(error),
        };
        let mut slots: Vec<_> = results.into_iter().map(Some).collect();
        slots.resize_with(total, || None);
        for (slot, run) in slots[range].iter_mut().zip(kept) {
            *slot = run;
        }
        return Err(match message {
            Some(message) => RunError::Bounded { message, kept: slots },
            None => RunError::Partial(slots),
        });
    }
    Ok(results)
}

#[cfg(test)]
#[path = "merge_runs_tests.rs"]
mod tests;
