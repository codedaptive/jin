pub(crate) fn prune_fault(scratch: &str, error: &std::io::Error) -> cjin_runner::MetFault {
    cjin_runner::MetFault {
        fault: cjin_cases::ToolFault::internal(), cause: format!("{scratch}: {error}"), met: std::time::Instant::now(),
    }
}

#[cfg(test)]
#[path = "prune_fault_tests.rs"]
mod tests;
