use std::time::Instant;

pub(crate) fn limit_first(limit_at: Option<Instant>, stop_at: Option<Instant>, seen: Instant) -> bool {
    limit_at.is_some_and(|end| end <= seen && stop_at.is_none_or(|at| at >= end))
}

#[cfg(test)]
#[path = "limit_first_tests.rs"]
mod tests;
