pub(crate) fn untagged(fault: &str) -> &str {
    fault.strip_prefix("4:").unwrap_or(fault)
}

#[cfg(test)]
#[path = "untagged_tests.rs"]
mod tests;
