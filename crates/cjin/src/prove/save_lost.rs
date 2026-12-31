pub(super) fn save_lost(error: &str) -> String {
    format!("{}{}", cjin_cases::STORE_NOT_READY_NOT_KEPT, crate::unusable_reason::unusable_reason(error))
}

#[cfg(test)]
#[path = "save_lost_tests.rs"]
mod tests;
