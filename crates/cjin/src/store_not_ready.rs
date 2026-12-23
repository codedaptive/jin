pub(crate) fn store_not_ready(detail: &str) -> String {
    crate::tool_fault::tool_fault(
        cjin_cases::STORE_NOT_READY,
        "The same command once the store is ready; if it stays slow, cjin prune first",
        detail,
    )
}

#[cfg(test)]
#[path = "store_not_ready_tests.rs"]
mod tests;
