//! A learning run (spec s8): one check run once, whole, under procio's tracer, and the tracked paths it read that
//! its cover leaves out.

mod collapse_folders;
mod learn_check;
mod learn_run;
mod repo_relative;
mod sort_reads;

#[cfg(test)]
mod collapse_folders_tests;
#[cfg(test)]
mod repo_relative_tests;
#[cfg(test)]
mod sort_reads_tests;

pub(crate) use collapse_folders::collapse_folders;
pub use learn_check::learn_check;
pub use learn_run::LearnRun;
pub(crate) use repo_relative::repo_relative;
pub(crate) use sort_reads::sort_reads;
