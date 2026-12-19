pub fn at_bound(error: &str) -> bool {
    !error.starts_with("1:") && !error.starts_with("4:")
        && error.contains("was stopped at the bound --within gave this invocation")
}

#[cfg(test)]
#[path = "at_bound_tests.rs"]
mod tests;
