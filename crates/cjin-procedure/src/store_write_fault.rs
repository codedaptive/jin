pub(crate) fn store_write_fault(error: &str) -> String {
    cjin_discovery::read_only_fault(error).unwrap_or_else(|| format!("4:{error}"))
}

#[cfg(test)]
#[path = "store_write_fault_tests.rs"]
mod tests;
