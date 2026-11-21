//! `reader_named`: the registered runner a check's `runner` value names.
//!
//! No sibling unit tests: `run/pinning_files_for_tests.rs` and `run/reader_for_tests.rs` prove it.

use super::reader::Reader;

/// The entry of `Reader::RUNNERS` whose runner is called `name`; `None` when no registered runner is.
pub(crate) fn reader_named(name: &str) -> Option<Reader> {
    Reader::RUNNERS.into_iter().find(|reader| reader.runner().is_some_and(|runner| runner.name == name))
}
