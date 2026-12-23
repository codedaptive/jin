pub(crate) fn save_failed(error: &str) -> bool {
    error.strip_prefix("4:").unwrap_or(error).lines()
        .any(|line| line.starts_with(cjin_cases::STORE_NOT_READY_NOT_KEPT))
}

#[cfg(test)]
#[path = "save_failed_tests.rs"]
mod tests;
