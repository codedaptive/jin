//! The covered entries a check's key is taken over, read from a commit's tree.

mod commit_entries;
mod content_from_tree;
mod entries_error;
mod is_under;
mod path_string;
mod tree_contents;

pub use commit_entries::commit_entries;
use content_from_tree::content_from_tree;
pub use entries_error::EntriesError;
use is_under::is_under;
use path_string::path_string;
use tree_contents::tree_contents;

#[cfg(test)]
mod content_from_tree_tests;
#[cfg(test)]
mod entries_error_tests;
#[cfg(test)]
mod is_under_tests;
#[cfg(test)]
mod path_string_tests;

// Tests on real files and git run in the integration group: their module name ends in `integration`, which the unit
// run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "commit_entries_tests.rs"]
mod commit_entries_integration;
#[cfg(test)]
#[path = "tree_contents_tests.rs"]
mod tree_contents_integration;
