//! The shared directory `validation/jin/<check folder>/`, each check's folder named by `check_folder_name`:
//! receipt files, read whole or lean (without each receipt's covered files), test lists and atomic writes.

mod check_dir;
mod check_folder_candidates;
mod check_folder_name;
mod check_folder_names;
mod directory_fingerprint;
mod directory_heads;
mod directory_listing;
mod directory_root;
mod is_json_file;
mod legacy_check_folder;
mod read_directory;
mod read_directory_heads;
mod read_test_list;
mod receipt_file_paths;
mod sorted_entries;
mod temp_path;
mod test_list_name;
mod write_atomic;
mod write_atomic_with;

pub use check_dir::check_dir;
pub use check_folder_candidates::check_folder_candidates;
pub use check_folder_name::check_folder_name;
pub(crate) use check_folder_names::check_folder_names;
pub use directory_fingerprint::directory_fingerprint;
pub use directory_heads::DirectoryHeads;
pub use directory_listing::DirectoryListing;
pub(crate) use directory_root::directory_root;
pub(crate) use is_json_file::is_json_file;
pub use legacy_check_folder::legacy_check_folder;
pub use read_directory::read_directory;
pub use read_directory_heads::read_directory_heads;
pub use read_test_list::read_test_list;
pub(crate) use receipt_file_paths::receipt_file_paths;
pub(crate) use sorted_entries::sorted_entries;
pub(crate) use temp_path::temp_path;
pub use test_list_name::test_list_name;
pub use write_atomic::write_atomic;
pub(crate) use write_atomic_with::write_atomic_with;

#[cfg(test)]
mod test_receipt;
#[cfg(test)]
pub(crate) use test_receipt::test_receipt;

#[cfg(test)]
mod check_dir_tests;
#[cfg(test)]
mod check_folder_candidates_tests;
#[cfg(test)]
mod check_folder_name_tests;
#[cfg(test)]
mod check_folder_names_tests;
// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "directory_fingerprint_tests.rs"]
mod directory_fingerprint_integration;
#[cfg(test)]
mod directory_heads_tests;
#[cfg(test)]
mod directory_listing_tests;
#[cfg(test)]
mod directory_root_tests;
#[cfg(test)]
#[path = "is_json_file_tests.rs"]
mod is_json_file_integration;
#[cfg(test)]
mod legacy_check_folder_tests;
#[cfg(test)]
#[path = "read_directory_tests.rs"]
mod read_directory_integration;
#[cfg(test)]
#[path = "read_directory_heads_tests.rs"]
mod read_directory_heads_integration;
#[cfg(test)]
#[path = "read_test_list_tests.rs"]
mod read_test_list_integration;
#[cfg(test)]
#[path = "receipt_file_paths_tests.rs"]
mod receipt_file_paths_integration;
#[cfg(test)]
#[path = "sorted_entries_tests.rs"]
mod sorted_entries_integration;
#[cfg(test)]
mod temp_path_tests;
#[cfg(test)]
mod test_list_name_tests;
#[cfg(test)]
#[path = "write_atomic_tests.rs"]
mod write_atomic_integration;
#[cfg(test)]
#[path = "write_atomic_with_tests.rs"]
mod write_atomic_with_integration;
