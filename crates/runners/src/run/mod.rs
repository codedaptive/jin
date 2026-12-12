//! Running one declared check (spec s8, s9, s10, s11): the command it starts, the tools it needs and their versions,
//! the watch over the run through procio, the outcome and test entries the check's reader gives what the run left,
//! the one rerun of a failed run's failing tests, the build time its log shows, the names of the tests it skipped,
//! whether the covered code stood still during the run, and the tests that went missing.
//! Past the 150-line ceiling because each source file's sibling test file is declared test-only here, one
//! `#[cfg(test)]` pair per file (small-code-files charter, Tests, line 60; the header reason is its line 40).

mod after_read;
mod before_and_package;
mod broken;
mod broken_line;
mod build_time_from;
mod build_time_from_log;
mod bun_starts;
mod cannot_execute;
mod check_folder;
mod check_run;
mod clean_version_output;
mod command_word;
mod counted_reader;
mod env_starts;
mod exited_times;
mod exited_verdict;
mod flaky_verdict;
mod hash_after;
mod hatch_starts;
mod in_repository_but;
mod inside_repo;
mod launched_at;
mod merge_rerun;
mod missing_for;
mod missing_tool;
mod move_results_aside;
mod move_results_into_store;
mod narrowed_words;
mod narrows;
mod node_starts;
mod not_available;
mod not_started;
mod npm_starts;
mod npx_starts;
mod option_words;
mod outcome_verdict;
mod pdm_starts;
mod pinning_files_for;
mod pipenv_starts;
mod pipx_starts;
mod pnpm_starts;
mod poetry_starts;
mod probe_cmd;
mod probed_words;
mod python_starts;
mod read_exited;
mod reader;
mod reader_for;
mod reader_named;
mod reader_report_command;
mod reader_runner;
mod repo_roots;
mod rerun_failed;
mod rerun_names;
mod results_path;
mod run_cargo_home;
mod run_check;
mod run_check_and_versions;
mod run_check_and_versions_with;
mod run_check_with;
mod run_command;
mod run_options;
mod run_token;
mod run_token_drop;
mod run_token_folder;
mod run_token_for;
mod run_token_make;
mod run_token_make_named;
mod run_token_name;
mod run_token_path;
mod run_token_random;
mod run_words;
mod rustup_starts;
mod rye_starts;
mod shell_not_found;
mod skipped_names;
mod stood_still;
mod token_at;
mod tool_at;
mod tool_form;
mod tool_versions;
mod unfound_tool;
mod uv_starts;
mod version_limit;
mod version_output;
mod version_probe;
mod versions_for;
mod versions_from;
mod versions_with;
mod watch;
mod watch_default;
mod xcrun_starts;
mod yarn_starts;

#[cfg(test)]
mod before_and_package_tests;
#[cfg(test)]
mod broken_line_tests;
#[cfg(test)]
mod build_time_tests;
#[cfg(test)]
mod bun_starts_tests;
#[cfg(test)]
mod cannot_execute_tests;
#[cfg(test)]
mod check_folder_tests;
#[cfg(test)]
mod check_run_tests;
#[cfg(test)]
mod command_word_tests;
#[cfg(test)]
mod counted_reader_tests;
#[cfg(test)]
mod env_starts_tests;
#[cfg(test)]
mod exited_times_tests;
#[cfg(test)]
mod exited_verdict_flaky_tests;
#[cfg(test)]
mod exited_verdict_slashes_pairs_tests;
#[cfg(test)]
mod exited_verdict_slashes_tests;
#[cfg(test)]
mod exited_verdict_test_outcome;
#[cfg(test)]
mod exited_verdict_test_read;
#[cfg(test)]
mod exited_verdict_test_verdict;
#[cfg(test)]
mod exited_verdict_tests;
#[cfg(test)]
mod flaky_verdict_tests;
#[cfg(test)]
mod hatch_starts_tests;
#[cfg(test)]
mod in_repository_but_tests;
#[cfg(test)]
mod inside_repo_tests;
#[cfg(test)]
mod launched_at_tests;
#[cfg(test)]
mod merge_rerun_tests;
#[cfg(test)]
mod missing_for_tests;
#[cfg(test)]
mod missing_tool_tests;
#[cfg(test)]
mod narrowed_words_tests;
#[cfg(test)]
mod narrows_tests;
#[cfg(test)]
mod node_starts_tests;
#[cfg(test)]
mod npm_starts_tests;
#[cfg(test)]
mod npx_starts_tests;
#[cfg(test)]
mod option_words_tests;
#[cfg(test)]
mod outcome_verdict_tests;
#[cfg(test)]
mod pdm_starts_tests;
#[cfg(test)]
mod pinning_files_for_tests;
#[cfg(test)]
mod pipenv_starts_tests;
#[cfg(test)]
mod pipx_starts_tests;
#[cfg(test)]
mod pnpm_starts_tests;
#[cfg(test)]
mod poetry_starts_tests;
#[cfg(test)]
mod probe_cmd_tests;
#[cfg(test)]
mod probed_words_tests;
#[cfg(test)]
mod python_starts_tests;
#[cfg(test)]
mod reader_for_tests;
#[cfg(test)]
mod rerun_names_tests;
#[cfg(test)]
mod run_cargo_home_tests;
#[cfg(test)]
mod run_command_tests;
#[cfg(test)]
mod run_token_folder_tests;
#[cfg(test)]
mod run_token_for_tests;
#[cfg(test)]
mod run_token_make_named_tests;
#[cfg(test)]
mod run_token_make_tests;
#[cfg(test)]
mod run_token_name_tests;
#[cfg(test)]
mod run_token_random_tests;
#[cfg(test)]
mod run_words_tests;
#[cfg(test)]
mod rustup_starts_tests;
#[cfg(test)]
mod rye_starts_tests;
#[cfg(test)]
mod shell_not_found_tests;
#[cfg(test)]
mod skipped_names_tests;
#[cfg(test)]
mod stood_still_tests;
#[cfg(test)]
mod test_check;
#[cfg(test)]
mod tool_at_tests;
#[cfg(test)]
mod tool_form_tests;
#[cfg(test)]
mod unfound_tool_tests;
#[cfg(test)]
mod uv_starts_tests;
#[cfg(test)]
mod version_probe_tests;
#[cfg(test)]
mod versions_from_tests;
#[cfg(test)]
mod versions_with_tests;
#[cfg(test)]
mod watch_default_tests;
#[cfg(test)]
mod xcrun_starts_tests;
#[cfg(test)]
mod yarn_starts_tests;

pub use build_time_from_log::build_time_from_log;
pub use check_run::CheckRun;
pub(crate) use check_folder::check_folder;
pub(crate) use clean_version_output::clean_version_output;
pub use narrows::narrows;
pub use pinning_files_for::pinning_files_for;
pub use probed_words::probed_words;
pub(crate) use reader_for::reader_for;
pub(crate) use reader_named::reader_named;
pub use run_check::run_check;
pub use run_check_and_versions::run_check_and_versions;
pub(crate) use run_check_and_versions_with::run_check_and_versions_with;
pub(crate) use run_check_with::run_check_with;
pub use run_options::RunOptions;
pub use run_token::RunToken;
pub use run_token_folder::run_token_folder;
pub(crate) use run_words::run_words;
pub use skipped_names::skipped_names;
pub(crate) use token_at::TokenAt;
pub(crate) use tool_at::tool_at;
pub use tool_versions::tool_versions;
pub(crate) use version_probe::version_probe;
pub(crate) use versions_for::versions_for;
pub(crate) use versions_with::versions_with;
pub use watch::Watch;
