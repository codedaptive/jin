//! Zone integration tests of tn across its modules: run_main with a fake seam and a HOME each test makes,
//! and `tn init`, `tn run`, `tn checks`, `tn status`, `tn proven`, `tn show` and
//! `tn reproduce` (with and without `--at`) through `Wired` in a git repository each test makes. Off unix `Wired`
//! answers `run` and `reproduce` with `SeamError::Broke`, so the tests that run a check or a reproduce fail there.

mod checks_verb_tests;
mod covers_glob_tests;
mod disputed_verb_tests;
mod init_verb_tests;
mod install_verb_tests;
mod platform_verb_tests;
mod proven_verb_tests;
pub(crate) mod publish_receipt;
mod reproduce_at_verb_tests;
mod reproduce_verb_support_tests;
mod reproduce_verb_tests;
mod run_main_tests;
mod run_verb_answer_tests;
mod run_verb_live_tests;
mod run_verb_measure_tests;
mod run_verb_support_tests;
mod run_verb_tests;
pub(crate) mod scratch_repo;
mod show_verb_fresh_dispute_tests;
mod show_verb_fresh_tests;
mod status_verb_tests;
