pub(crate) fn save_failed(kept: Option<bool>) -> bool {
    kept == Some(false)
}

#[cfg(test)]
#[path = "save_failed_tests.rs"]
mod tests;
