pub(crate) fn prune_fault(scratch: &str, error: &std::io::Error) -> String {
    cjin_cases::ToolFault::internal().error(&format!("{scratch}: {error}"))
}

#[cfg(test)]
#[path = "prune_fault_tests.rs"]
mod tests;
