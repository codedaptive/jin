//! args: the command line, parsed into a `Command`.
mod checks_args;
mod command;
mod level_value;
mod option_error;
mod parse_args;
mod parse_checks;
mod parse_proven;
mod parse_run;
mod parse_show;
mod parse_status;
mod proven_args;
mod run_args;
mod show_args;
mod status_args;
mod usage_error;

pub use checks_args::ChecksArgs;
pub use command::Command;
pub use parse_args::parse_args;
pub use proven_args::ProvenArgs;
pub use run_args::RunArgs;
pub use show_args::ShowArgs;
pub use status_args::StatusArgs;
pub use usage_error::UsageError;

#[cfg(test)]
mod level_value_tests;
#[cfg(test)]
mod option_error_tests;
#[cfg(test)]
mod parse_args_tests;
#[cfg(test)]
mod parse_checks_tests;
#[cfg(test)]
mod parse_proven_tests;
#[cfg(test)]
mod parse_run_tests;
#[cfg(test)]
mod parse_show_tests;
#[cfg(test)]
mod parse_status_tests;
