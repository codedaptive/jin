pub fn never_equal(hash: &str) -> bool {
    hash == crate::UNCHECKED || hash.starts_with(crate::UNREADABLE)
}

#[cfg(test)]
#[path = "never_equal_tests.rs"]
mod never_equal_tests;
