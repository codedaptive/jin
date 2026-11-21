//! The git layer: git run through procio on one repository, and pure readers of what it printed, so every reader
//! is tested on literal output.

mod commit_reader;
mod content_from_tree;
mod is_under;
mod list_tree;
mod parse_cat_file_batch;
mod parse_ls_tree;
mod path_string;
mod read_blobs;
mod run_git;
mod tree_contents;
mod tree_entry;

pub(crate) use commit_reader::CommitReader;
pub(crate) use content_from_tree::content_from_tree;
pub(crate) use is_under::is_under;
pub(crate) use list_tree::list_tree;
pub(crate) use parse_cat_file_batch::parse_cat_file_batch;
pub(crate) use parse_ls_tree::parse_ls_tree;
pub(crate) use path_string::path_string;
pub(crate) use read_blobs::read_blobs;
pub(crate) use run_git::run_git;
pub(crate) use tree_contents::tree_contents;
pub(crate) use tree_entry::TreeEntry;

#[cfg(test)]
mod commit_reader_tests;
#[cfg(test)]
mod content_from_tree_tests;
#[cfg(test)]
mod is_under_tests;
#[cfg(test)]
mod parse_cat_file_batch_tests;
#[cfg(test)]
mod parse_ls_tree_tests;
#[cfg(test)]
mod path_string_tests;
#[cfg(test)]
mod tree_entry_tests;

// Tests on real files and git run in the integration group: their module name ends in `integration`, which the unit
// run skips (scripts/test_one.sh).
#[cfg(test)]
pub(crate) mod test_repo;
#[cfg(test)]
#[path = "list_tree_tests.rs"]
mod list_tree_integration;
#[cfg(test)]
#[path = "read_blobs_tests.rs"]
mod read_blobs_integration;
#[cfg(test)]
#[path = "run_git_tests.rs"]
mod run_git_integration;
#[cfg(test)]
#[path = "tree_contents_tests.rs"]
mod tree_contents_integration;
