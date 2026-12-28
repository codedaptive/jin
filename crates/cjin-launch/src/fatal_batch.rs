use super::Batch;
use cjin_runner::{Ending, RunError};

pub(super) fn fatal_batch(from: usize, mut error: RunError) -> Batch {
    if !matches!(error.ending, Ending::Fatal(_)) || error.kept.is_empty() {
        return vec![(from, Some(Err(error)))];
    }
    let later = error.kept.split_off(1);
    let mut batch = vec![(from, Some(Err(error)))];
    for (offset, slot) in later.into_iter().enumerate() {
        if let Some(run) = slot {
            batch.push((from + offset + 1, Some(Ok(run))));
        }
    }
    batch
}

#[cfg(test)]
#[path = "fatal_batch_tests.rs"]
mod tests;
