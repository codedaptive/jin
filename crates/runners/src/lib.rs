//! runners: one declared check's run, started through procio and watched for hangs and its limit, and each
//! runner's reading of what the run left: the outcome it gives (`receipts::Outcome`: verdict, reason, exit code),
//! the test entries it finds and the build time its log shows, each runner filling the seam in `runner` (spec s10)
//! from its own folder; and a learning run (`learn`), one check run under procio's tracer, its reads sorted against
//! the check's cover.

pub mod broken;
pub mod cargo;
pub mod command;
pub mod cover;
pub mod entry;
pub mod go;
pub mod junit;
pub mod learn;
pub mod measure;
pub mod pytest;
pub mod reach;
pub mod reproduce;
pub mod run;
pub mod runner;
pub mod sealed;
pub mod swift;
pub mod text;
pub mod vitest;

pub use cover::{absent_paths, covered_code_and_package_in, covered_code_in, covered_hash_and_package_in};
pub use cover::{command_inputs, covered_hash_in, folder_clean, missing_from_disk, takes_in, CommandInputs};
pub use cover::{folder_listing, outside_state, read_folder, read_folder_typed, way_finding_in, way_finding_reads};
pub use cover::{Absence, CoveredCode, EntriesReader, FolderRead, InputState, OutsideState, ReadError, ReadErrorKind};
pub use entry::{TestEntry, TestOutcome, TestTime};
pub use learn::{learn_check_with_token, LearnRun};
pub use reach::run_reach_and_versions;
pub use reach::{reach_command, reach_filter, reach_unplaced};
pub use run::{build_time_from_log, narrows, pinning_files_for, probed_words, skipped_names, tool_versions};
pub use run::{run_token_folder, CheckRun, RunOptions, RunToken, Watch};
pub use run::{run_check, run_check_and_versions};
