use super::Batch;
use cjin_runner::RunError;

pub(super) fn pending_batch(from: usize, len: usize, mut error: RunError) -> Batch {
    let mut kept = std::mem::take(&mut error.kept).into_iter();
    (from..from + len)
        .map(|at| (at, Some(Err(error.clone().with_kept(kept.next().into_iter().collect())))))
        .collect()
}

#[cfg(test)]
#[path = "pending_batch_tests.rs"]
mod tests;
