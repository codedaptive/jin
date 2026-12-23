pub fn at_bound(error: &str) -> bool {
    !error.starts_with("1:") && error.contains(crate::BOUND_STOP)
}

#[cfg(test)]
#[path = "at_bound_tests.rs"]
mod tests;
