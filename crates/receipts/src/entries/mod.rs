//! The covered entries a check's key is taken over, read from a commit's tree.

mod commit_entries;
mod entries_error;

pub use commit_entries::commit_entries;
pub use entries_error::EntriesError;

#[cfg(test)]
mod entries_error_tests;

// Tests on real files and git run in the integration group: their module name ends in `integration`, which the unit
// run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "commit_entries_tests.rs"]
mod commit_entries_integration;
