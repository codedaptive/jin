pub(crate) fn ended_by_jin(requested: bool, limit_first: bool) -> bool {
    requested && !limit_first
}

#[cfg(test)]
#[path = "ended_by_jin_tests.rs"]
mod tests;
