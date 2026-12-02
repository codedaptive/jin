//! The covered code of a check's folder (spec s8): every entry git sees, read from disk (from the index or the commit
//! when the folder's sparse patterns leave it out), and the hash over the ones the check covers.

mod absence;
mod absence_of;
mod absent_entry;
mod absent_paths;
mod blob_contents;
mod covered_code;
mod covered_code_in;
mod covered_hash;
mod covered_hash_in;
mod disk_executable;
mod entries_reader;
mod file_content;
mod folder_absences;
mod folder_listing;
mod folder_read;
mod in_cover;
mod in_sparse_patterns;
mod index_ids;
mod jj_sparse;
mod left_out_contents;
mod link_target_bytes;
mod list_folder;
mod list_gitlinks;
mod listed_paths;
mod nested_repository;
mod own_top;
mod read_covered_code;
mod read_entry;
mod read_folder;
mod read_untracked;
mod repository_changes;
mod same_folder;
mod sparse_list_patterns;
mod submodule_content;
mod uncommitted_bytes;
mod untracked_path;
mod wanted_entries;

#[cfg(test)]
mod absence_of_tests;
#[cfg(test)]
mod cover_check;
#[cfg(test)]
mod covered_code_in_tests;
#[cfg(test)]
mod covered_hash_in_tests;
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
mod in_sparse_patterns_tests;
#[cfg(test)]
mod index_ids_tests;
#[cfg(test)]
mod link_target_bytes_tests;
#[cfg(test)]
mod listed_paths_tests;
#[cfg(test)]
mod same_folder_tests;
#[cfg(test)]
mod sparse_list_patterns_tests;
#[cfg(test)]
mod uncommitted_bytes_tests;
#[cfg(test)]
mod wanted_entries_tests;

pub use absence::Absence;
pub use absent_paths::absent_paths;
pub use covered_code::CoveredCode;
pub use covered_code_in::covered_code_in;
pub use covered_hash_in::covered_hash_in;
pub use entries_reader::EntriesReader;
pub use folder_listing::folder_listing;
pub use folder_read::FolderRead;
pub(crate) use list_gitlinks::list_gitlinks;
pub(crate) use own_top::own_top;
pub use read_covered_code::read_covered_code;
pub use read_folder::read_folder;
