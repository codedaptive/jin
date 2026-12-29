pub(super) fn vacuum_outcome<E: std::fmt::Display>(result: Result<(), E>) -> (bool, Option<String>) {
    match result {
        Ok(()) => (true, None),
        Err(e) => (false, Some(e.to_string())),
    }
}

#[cfg(test)]
#[path = "vacuum_outcome_tests.rs"]
mod tests;
