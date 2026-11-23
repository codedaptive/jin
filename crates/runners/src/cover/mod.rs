//! The covered code of a check's folder (spec s8): every entry git sees, read from disk, and the hash over the ones
//! the check covers.

mod covered_code;
mod covered_hash;
mod entries_reader;
mod folder_listing;
#[cfg(unix)]
mod git_stdout;
mod in_cover;
#[cfg(unix)]
mod list_folder;
#[cfg(unix)]
mod list_gitlinks;
#[cfg(unix)]
mod nested_repository;
#[cfg(unix)]
mod own_top;
mod parse_gitlinks;
mod parse_listing;
#[cfg(unix)]
mod read_covered_code;
#[cfg(unix)]
mod read_entry;
#[cfg(unix)]
mod read_untracked;
#[cfg(unix)]
mod repository_changes;
mod same_folder;
#[cfg(unix)]
mod submodule_content;
mod uncommitted_bytes;
mod untracked_path;

#[cfg(test)]
mod cover_check;
#[cfg(test)]
mod covered_hash_tests;
#[cfg(test)]
mod entries_reader_tests;
#[cfg(test)]
mod folder_listing_tests;
#[cfg(test)]
mod in_cover_tests;
#[cfg(test)]
mod parse_gitlinks_tests;
#[cfg(test)]
mod parse_listing_tests;
#[cfg(test)]
mod same_folder_tests;
#[cfg(test)]
mod uncommitted_bytes_tests;

pub use covered_code::CoveredCode;
pub use entries_reader::EntriesReader;
pub use folder_listing::folder_listing;
#[cfg(unix)]
pub(crate) use list_gitlinks::list_gitlinks;
#[cfg(unix)]
pub(crate) use own_top::own_top;
#[cfg(unix)]
pub use read_covered_code::read_covered_code;
