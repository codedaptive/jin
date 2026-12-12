//! Zone integration tests of ccjin across its modules: run_main_env with a fake seam and a HOME each test makes,
//! and `ccjin init`, `ccjin run`, `ccjin checks`, `ccjin clean`, `ccjin status`, `ccjin proven`, `ccjin show`,
//! `ccjin stats` and `ccjin reproduce` (with and without `--at`) through `Wired` in a git repository each test makes,
//! `Wired.run` itself with and without `ccwuji` on PATH,
//! non-colocated jj folders, and `wired_status_with` with counting seams.

mod broken_run_moved_results_tests;
mod caller_env_verb_tests;
mod checks_verb_tests;
mod checks_verb_signature_tests;
#[cfg(unix)]
mod child_path;
mod clean_verb_tests;
mod covers_glob_tests;
mod disputed_verb_tests;
mod fake_pytest;
mod flaky_exit_verb_tests;
mod flaky_verb_tests;
mod init_verb_tests;
mod install_verb_tests;
mod jj_missing_verb_tests;
mod learn_verb_tests;
mod left_out_check_file_tests;
#[cfg(unix)]
mod moot_mode_tests;
mod not_a_receipt_verb_tests;
mod not_git_repo_verb_tests;
mod one_folder_read_tests;
mod parallel_checks_verb_tests;
#[cfg(unix)]
mod pasted_quoted_paths_tests;
mod platform_verb_tests;
mod proven_verb_tests;
pub(crate) mod publish_receipt;
pub(crate) mod publish_receipt_on_platform;
mod receipts_local_verb_tests;
mod reproduce_at_verb_tests;
mod reproduce_verb_support_tests;
mod reproduce_verb_tests;
mod results_kept_verb_tests;
mod run_log_path_tests;
mod run_main_tests;
mod run_names_changed_tests;
mod run_printed_in_sh;
mod run_printed_step;
mod run_verb_answer_tests;
mod run_verb_ignored_left_out_tests;
mod run_verb_live_tests;
#[cfg(unix)]
mod run_verb_log_tail_tests;
mod run_verb_measure_tests;
mod run_verb_outside_tests;
mod run_verb_replaces_tests;
mod run_verb_session_tests;
mod run_verb_stood_still_tests;
mod run_verb_support_tests;
mod run_verb_tests;
pub(crate) mod scratch_repo;
mod select_by_cover_verb_tests;
pub(crate) mod shell_words;
mod show_verb_fresh_dispute_tests;
mod show_verb_fresh_tests;
mod show_verb_legacy_tests;
mod show_verb_measure_tests;
mod show_verb_pins_tests;
mod show_verb_problems_tests;
mod show_verdict_answers_tests;
pub(crate) mod staged_fixture_log;
mod stats_verb_tests;
mod status_changed_files_tests;
mod status_names_changed_tests;
mod status_selector_tests;
mod status_sparse_query_fails_tests;
mod status_verb_tests;
mod wired_run_tests;
#[cfg(unix)]
mod wuji_child;
