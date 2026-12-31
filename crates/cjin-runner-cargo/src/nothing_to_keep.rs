pub(super) fn nothing_to_keep(faulted: bool, failures: &[Option<(String, String)>]) -> bool {
    !faulted && failures.iter().all(Option::is_none)
}

#[cfg(test)]
#[path = "nothing_to_keep_tests.rs"]
mod tests;
