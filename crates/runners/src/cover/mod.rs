//! The covered code of a check's folder (spec s8): every entry git sees, read from disk (from the index or the commit
//! when the folder's sparse patterns leave it out), and the hash over the ones the check covers; and the state of the
//! inputs a check reads from outside the repository.
//!
//! Over 150 lines: the folder's bridge, one declaration per file.

mod absence;
mod absence_of;
mod added_ids;
mod absent_entry;
mod absent_paths;
mod blob_contents;
mod checkout_state;
mod command_cover;
mod command_input;
mod command_input_words;
mod command_inputs;
mod command_inputs_type;
mod covered_changes;
mod covered_code;
mod covered_code_and_package_in;
mod covered_code_in;
mod covered_entries_for;
mod covered_hash_and_package_in;
mod covered_hash;
mod covered_hash_over;
mod covered_hash_in;
mod deleted_paths;
mod disk_executable;
mod entries_reader;
mod entries_reader_of;
mod entry_file_kind;
mod exec_bit_git_reads;
mod file_bytes;
mod file_content;
mod folder_absences;
mod folder_clean;
mod folder_kind;
mod folder_kind_type;
mod folder_listing;
mod folder_read;
mod folder_read_entries;
mod head_commit;
mod input_state;
mod input_state_at;
mod in_sparse_patterns;
mod index_ids;
mod is_jj_input;
mod is_jj_name;
mod is_jj_path;
mod is_jj_workspace;
mod jj_read;
mod jj_sparse;
mod jj_workspace_entries;
mod left_out_contents;
mod left_out_holds;
mod left_out_paths;
mod left_out_reads;
mod left_out_type;
mod link_target_bytes;
mod list_folder;
mod list_gitlinks;
mod listed_paths;
mod missing_from_disk;
mod nested_entries;
mod nested_repository;
mod on_disk;
mod outside_state;
mod outside_state_type;
mod own_edits;
mod own_top;
mod package_paths;
mod normalise;
mod path_is_dir;
mod read_covered_code;
mod read_entry;
mod read_error;
mod read_error_kind;
mod read_folder;
mod read_folder_typed;
mod read_untracked;
mod repository_changes;
mod same_folder;
mod sparse_edits;
mod sparse_list_patterns;
mod store_commit;
mod submodule_content;
mod takes_in;
mod takes_in_with;
mod tree_digest;
mod uncommitted_bytes;
mod unseen_paths;
mod untracked_path;
mod walk_folder;
mod walk_skips;
mod wanted_entries;
mod way_finding_in;
mod way_finding_reads;

#[cfg(test)]
mod absence_of_tests;
#[cfg(test)]
mod added_ids_tests;
#[cfg(test)]
mod checkout_state_tests;
#[cfg(test)]
mod command_cover_tests;
#[cfg(test)]
mod command_input_words_tests;
#[cfg(test)]
mod cover_check;
#[cfg(test)]
mod covered_changes_tests;
#[cfg(test)]
mod covered_code_in_tests;
#[cfg(test)]
mod covered_entries_for_tests;
#[cfg(test)]
mod covered_hash_and_package_in_tests;
#[cfg(test)]
mod covered_hash_in_tests;
#[cfg(test)]
mod covered_hash_over_tests;
#[cfg(test)]
mod covered_hash_tests;
#[cfg(test)]
mod deleted_paths_tests;
#[cfg(test)]
mod entries_reader_of_tests;
#[cfg(test)]
mod entries_reader_tests;
#[cfg(test)]
mod entry_file_kind_tests;
#[cfg(test)]
mod exec_bit_git_reads_tests;
#[cfg(test)]
mod file_content_tests;
#[cfg(test)]
mod folder_listing_tests;
#[cfg(test)]
mod folder_read_entries_tests;
#[cfg(test)]
mod in_sparse_patterns_tests;
#[cfg(test)]
mod index_ids_tests;
#[cfg(test)]
mod is_jj_name_tests;
#[cfg(test)]
mod is_jj_path_tests;
#[cfg(test)]
mod left_out_holds_tests;
#[cfg(test)]
mod left_out_reads_tests;
#[cfg(test)]
mod link_target_bytes_tests;
#[cfg(test)]
mod listed_paths_tests;
#[cfg(test)]
mod normalise_tests;
#[cfg(test)]
mod own_edits_tests;
#[cfg(test)]
mod package_paths_tests;
#[cfg(test)]
mod same_folder_tests;
#[cfg(test)]
mod sparse_list_patterns_tests;
#[cfg(test)]
mod takes_in_tests;
#[cfg(test)]
mod takes_in_with_tests;
#[cfg(test)]
mod tree_digest_tests;
#[cfg(test)]
mod uncommitted_bytes_tests;
#[cfg(test)]
mod unseen_paths_tests;
#[cfg(test)]
mod walk_skips_tests;
#[cfg(test)]
mod wanted_entries_tests;
#[cfg(test)]
mod way_finding_in_tests;

pub use absence::Absence;
pub use absent_paths::absent_paths;
pub(crate) use command_cover::command_cover;
pub(crate) use command_input_words::command_input_words;
pub use command_inputs::command_inputs;
pub use command_inputs_type::CommandInputs;
pub(crate) use covered_changes::covered_changes;
pub use covered_code::CoveredCode;
pub use covered_code_and_package_in::covered_code_and_package_in;
pub use covered_code_in::covered_code_in;
pub(crate) use covered_entries_for::covered_entries_for;
pub use covered_hash_and_package_in::covered_hash_and_package_in;
pub use covered_hash_in::covered_hash_in;
pub(crate) use covered_hash_over::covered_hash_over;
pub use entries_reader::EntriesReader;
pub use folder_clean::folder_clean;
pub use folder_listing::folder_listing;
pub use folder_read::FolderRead;
pub use input_state::InputState;
pub(crate) use left_out_paths::left_out_paths;
pub(crate) use list_gitlinks::list_gitlinks;
pub use missing_from_disk::missing_from_disk;
pub(crate) use normalise::normalise;
pub use outside_state::outside_state;
pub use outside_state_type::OutsideState;
pub(crate) use own_top::own_top;
pub(crate) use package_paths::package_paths;
pub(crate) use path_is_dir::path_is_dir;
pub use read_covered_code::read_covered_code;
pub use read_error::ReadError;
pub use read_error_kind::ReadErrorKind;
pub use read_folder::read_folder;
pub use read_folder_typed::read_folder_typed;
pub use takes_in::takes_in;
pub(crate) use takes_in_with::takes_in_with;
pub use way_finding_in::way_finding_in;
pub use way_finding_reads::way_finding_reads;
