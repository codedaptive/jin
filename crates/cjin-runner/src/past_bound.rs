use std::time::Instant;

pub fn past_bound(seen: Instant, bound: Option<Instant>) -> bool {
    bound.is_some_and(|end| seen > end)
}

#[cfg(test)]
#[path = "past_bound_tests.rs"]
mod tests;
