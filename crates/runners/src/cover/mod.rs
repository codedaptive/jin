//! The covered code of a check's folder (spec s8): every entry git sees, read from disk, and the hash over the ones
//! the check covers.

mod covered_code;
mod covered_hash;
mod disk_executable;
mod entries_reader;
mod file_content;
mod folder_listing;
mod in_cover;
mod link_target_bytes;
mod list_folder;
mod list_gitlinks;
mod listed_paths;
mod nested_repository;
mod own_top;
mod read_covered_code;
mod read_entry;
mod read_untracked;
mod repository_changes;
mod same_folder;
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
mod file_content_tests;
#[cfg(test)]
mod folder_listing_tests;
#[cfg(test)]
mod in_cover_tests;
#[cfg(test)]
mod link_target_bytes_tests;
#[cfg(test)]
mod listed_paths_tests;
#[cfg(test)]
mod same_folder_tests;
#[cfg(test)]
mod uncommitted_bytes_tests;

pub use covered_code::CoveredCode;
pub use entries_reader::EntriesReader;
pub use folder_listing::folder_listing;
pub(crate) use list_gitlinks::list_gitlinks;
pub(crate) use own_top::own_top;
pub use read_covered_code::read_covered_code;
