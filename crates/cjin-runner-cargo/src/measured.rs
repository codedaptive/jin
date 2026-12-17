pub(crate) fn measured(bytes: usize) -> usize {
    bytes + 1 + 8
}

#[cfg(test)]
#[path = "measured_tests.rs"]
mod tests;
