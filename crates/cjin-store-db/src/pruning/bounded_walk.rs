use std::time::Duration;

type Step<'a, E> = dyn FnMut() -> Result<bool, E> + 'a;

pub(super) fn bounded_walk<E>(
    budget: Duration, batch_time: Duration, batch_size: usize,
    elapsed: impl Fn() -> Duration,
    mut batch: impl FnMut(&dyn Fn(&mut Step<'_, E>) -> Result<bool, E>) -> Result<bool, E>,
) -> Result<bool, E> {
    loop {
        let finished = batch(&|step| {
            let end = budget.min(elapsed().saturating_add(batch_time));
            for _ in 0..batch_size.max(1) {
                if step()? {
                    return Ok(true);
                }
                if elapsed() >= end {
                    break;
                }
            }
            Ok(false)
        })?;
        if finished || elapsed() >= budget {
            return Ok(finished);
        }
    }
}

#[cfg(test)]
#[path = "bounded_walk_tests.rs"]
mod tests;
