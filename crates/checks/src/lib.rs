//! checks: reads the check file a repository declares, works out what a package cover stands for, and proposes a
//! check file for a repository's top.
//! Over 150 lines: one `mod` line per file of the crate and its `pub use` lines; a bridge holds no logic to split.

mod as_bool;
mod as_env;
mod as_limit;
mod as_paths;
mod as_string;
mod as_strings;
mod built_packages;
mod cargo_package;
mod cargo_packages;
mod check;
mod check_file;
mod check_new;
mod checked;
mod cover;
mod cover_error;
mod cover_error_display;
mod cover_item_covers;
mod cover_positions;
mod definition_with_numbers;
mod entry_kind;
mod find_package;
mod folder_entry;
mod folder_file;
mod folder_prefixes;
mod glob_matches;
mod has_package;
mod has_pytest;
mod is_cover_glob;
mod is_never_covered;
mod kind;
mod kind_word;
mod launcher;
mod launcher_for;
mod launchers;
mod line_col;
mod measure_number;
mod measure_numbers;
mod manifest_folders;
mod manifest_from_run;
mod manifest_path;
mod member_folders;
mod nearest_package;
mod nearest_workspace;
mod neither_table;
mod outside_members;
mod package_cover;
mod package_folders;
mod package_from_run;
mod package_in_run;
mod package_name;
mod parent_folder;
mod path_closure;
mod path_dependencies;
mod problem;
mod problem_display;
mod program_base_name;
mod propose_check_file_with_also;
mod proposal;
mod proposal_text;
mod read_cargo_package;
mod read_check;
mod read_checks;
mod read_cover;
mod read_field;
mod read_file;
mod read_fresh;
mod read_id;
mod read_kind;
mod read_manifest;
mod read_numbers;
mod read_platforms;
mod read_repo_file;
mod read_run;
mod read_starts;
mod read_toml_file;
mod render_check_file;
mod repo_reader;
mod resolve_package_cover;
mod resolve_path;
mod run_options;
mod runner_from_run;
mod shape;
mod split_command;
mod to_problem;
mod top;
mod tracked_manifest;
mod unknown_keys;
mod value_error;
mod with_check_table;

#[cfg(test)]
mod as_bool_tests;
#[cfg(test)]
mod as_env_tests;
#[cfg(test)]
mod as_limit_tests;
#[cfg(test)]
mod as_paths_tests;
#[cfg(test)]
mod as_string_tests;
#[cfg(test)]
mod as_strings_tests;
#[cfg(test)]
mod built_packages_tests;
#[cfg(test)]
mod cargo_packages_tests;
#[cfg(test)]
mod check_new_tests;
#[cfg(test)]
mod cover_error_display_tests;
#[cfg(test)]
mod cover_error_tests;
#[cfg(test)]
mod cover_item_covers_tests;
#[cfg(test)]
mod cover_positions_tests;
#[cfg(test)]
mod definition_with_numbers_tests;
#[cfg(test)]
mod find_package_named_tests;
#[cfg(test)]
mod find_package_run_tests;
#[cfg(test)]
mod find_package_tests;
#[cfg(test)]
mod folder_file_tests;
#[cfg(test)]
mod folder_prefixes_tests;
#[cfg(test)]
mod glob_matches_tests;
#[cfg(test)]
mod has_package_tests;
#[cfg(test)]
mod has_pytest_tests;
#[cfg(test)]
mod is_cover_glob_tests;
#[cfg(test)]
mod is_never_covered_tests;
#[cfg(test)]
mod kind_word_tests;
#[cfg(test)]
mod launcher_for_tests;
#[cfg(test)]
mod launchers_tests;
#[cfg(test)]
mod line_col_tests;
#[cfg(test)]
mod manifest_folders_tests;
#[cfg(test)]
mod manifest_from_run_tests;
#[cfg(test)]
mod measure_numbers_tests;
#[cfg(test)]
mod manifest_path_tests;
#[cfg(test)]
mod member_folders_tests;
#[cfg(test)]
mod nearest_package_tests;
#[cfg(test)]
mod nearest_workspace_tests;
#[cfg(test)]
mod neither_table_tests;
#[cfg(test)]
mod outside_members_command_tests;
#[cfg(test)]
mod outside_members_manifest_path_tests;
#[cfg(test)]
mod outside_members_members_tests;
#[cfg(test)]
mod outside_members_names_tests;
#[cfg(test)]
mod outside_members_no_workspace_tests;
#[cfg(test)]
mod outside_members_outside_reads_tests;
#[cfg(test)]
mod outside_members_select_tests;
#[cfg(test)]
mod outside_members_tests;
#[cfg(test)]
mod package_cover_tests;
#[cfg(test)]
mod package_folders_tests;
#[cfg(test)]
mod package_from_run_tests;
#[cfg(test)]
mod package_name_tests;
#[cfg(test)]
mod parent_folder_tests;
#[cfg(test)]
mod path_closure_tests;
#[cfg(test)]
mod path_dependencies_tests;
#[cfg(test)]
mod problem_display_tests;
#[cfg(test)]
mod program_base_name_tests;
#[cfg(test)]
mod propose_check_file_with_also_cargo_tests;
#[cfg(test)]
mod propose_check_file_with_also_shapes_tests;
#[cfg(test)]
mod propose_check_file_with_also_tests;
#[cfg(test)]
mod propose_check_file_with_also_writes_tests;
#[cfg(test)]
mod read_cargo_package_tests;
#[cfg(test)]
mod read_check_tests;
#[cfg(test)]
mod read_checks_tests;
#[cfg(test)]
mod read_cover_tests;
#[cfg(test)]
mod read_field_tests;
#[cfg(test)]
mod read_file_tests;
#[cfg(test)]
mod read_fresh_tests;
#[cfg(test)]
mod read_id_tests;
#[cfg(test)]
mod read_kind_tests;
#[cfg(test)]
mod read_manifest_tests;
#[cfg(test)]
mod read_numbers_tests;
#[cfg(test)]
mod read_platforms_tests;
#[cfg(test)]
mod read_repo_file_tests;
#[cfg(test)]
mod read_run_tests;
#[cfg(test)]
mod read_starts_tests;
#[cfg(test)]
mod read_toml_file_tests;
#[cfg(test)]
mod render_check_file_tests;
#[cfg(test)]
mod resolve_package_cover_tests;
#[cfg(test)]
mod resolve_path_tests;
#[cfg(test)]
mod run_options_tests;
#[cfg(test)]
mod runner_from_run_tests;
#[cfg(test)]
mod split_command_tests;
#[cfg(test)]
mod test_file;
#[cfg(test)]
mod test_reader;
#[cfg(test)]
mod to_problem_tests;
#[cfg(test)]
mod top_tests;
#[cfg(test)]
mod tracked_manifest_tests;
#[cfg(test)]
mod unknown_keys_tests;
#[cfg(test)]
mod with_check_table_tests;

pub use check::Check;
pub use check_file::CheckFile;
pub use checked::Checked;
pub use cover::Cover;
pub use cover_error::CoverError;
pub use cover_item_covers::cover_item_covers;
pub use cover_positions::cover_positions;
pub use definition_with_numbers::definition_with_numbers;
pub use entry_kind::EntryKind;
pub use folder_entry::FolderEntry;
pub use folder_prefixes::folder_prefixes;
pub use glob_matches::glob_matches;
pub use is_cover_glob::is_cover_glob;
pub use is_never_covered::is_never_covered;
pub use kind::Kind;
pub use kind_word::kind_word;
pub use launcher::Launcher;
pub use launcher_for::launcher_for;
pub use launchers::LAUNCHERS;
pub use measure_number::MeasureNumber;
pub use measure_numbers::measure_numbers;
pub use outside_members::outside_members;
pub use package_cover::package_cover;
pub use problem::Problem;
pub use program_base_name::program_base_name;
pub use propose_check_file_with_also::propose_check_file_with_also;
pub use proposal::Proposal;
pub use read_checks::read_checks;
pub use repo_reader::RepoReader;
pub use resolve_package_cover::resolve_package_cover;
pub use runner_from_run::runner_from_run;
pub use shape::Shape;
