pub(crate) fn ended_by_jin(stopped: bool, own_status: bool, requested: bool) -> bool {
    requested && (stopped || !own_status)
}

#[cfg(test)]
#[path = "ended_by_jin_tests.rs"]
mod tests;
