pub(crate) fn saved(error: &str, lost: bool) -> bool {
    !lost && !crate::save_failed::save_failed(error)
}

#[cfg(test)]
#[path = "saved_tests.rs"]
mod tests;
