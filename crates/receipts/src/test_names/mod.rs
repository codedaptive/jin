//! The list of test names a run found: its text, its hash and the names that went missing.

mod missing_tests;
mod test_list_hash;
mod test_list_text;

pub use missing_tests::missing_tests;
pub use test_list_hash::test_list_hash;
pub use test_list_text::test_list_text;

#[cfg(test)]
mod missing_tests_tests;
#[cfg(test)]
mod test_list_hash_tests;
#[cfg(test)]
mod test_list_text_tests;
