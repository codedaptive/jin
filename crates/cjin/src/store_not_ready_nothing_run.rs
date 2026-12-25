pub(crate) fn store_not_ready_nothing_run(cause: &str) -> String {
    crate::store_not_ready::store_not_ready(&format!(
        "{}{}", cjin_cases::STORE_NOT_READY_NOTHING_RUN, crate::unusable_reason::unusable_reason(cause)
    ))
}

#[cfg(test)]
#[path = "store_not_ready_nothing_run_tests.rs"]
mod tests;
