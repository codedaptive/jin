//! `after_count`: the arguments Swift Testing lists after their count.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads rows and issues of one and of several arguments through
//! `read_tests`.

/// The text after `N argument(s) `.
pub(super) fn after_count(text: &str) -> Option<&str> {
    let counted = text.split_once(' ')?.1;
    counted.strip_prefix("arguments ").or_else(|| counted.strip_prefix("argument "))
}
