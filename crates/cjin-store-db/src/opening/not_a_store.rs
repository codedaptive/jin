pub(super) fn not_a_store(header: &[u8]) -> bool {
    !header.is_empty() && !header.starts_with(b"SQLite format 3\0")
}

#[cfg(test)]
#[path = "not_a_store_tests.rs"]
mod tests;
