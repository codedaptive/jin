//! args: the command line, parsed into a `Command`.
mod checks_args;
mod clean_args;
mod claim_arg;
mod claim_value;
mod command;
mod init_args;
mod install_args;
mod learn_args;
mod level_value;
mod option_error;
mod parse_args;
mod parse_checks;
mod parse_clean;
mod parse_init;
mod parse_install_args;
mod parse_learn;
mod parse_proven;
mod parse_reproduce;
mod parse_run;
mod parse_show;
mod parse_stats;
mod parse_status;
mod parse_uninstall_args;
mod proven_args;
mod reproduce_args;
mod run_args;
mod show_args;
mod stats_args;
mod status_args;
mod time_value;
mod tolerance_value;
mod uninstall_args;
mod usage_error;

pub use checks_args::ChecksArgs;
pub use claim_arg::ClaimArg;
pub use clean_args::CleanArgs;
pub use command::Command;
pub use init_args::InitArgs;
pub use install_args::InstallArgs;
pub use learn_args::LearnArgs;
pub use parse_args::parse_args;
pub use parse_install_args::parse_install_args;
pub use parse_uninstall_args::parse_uninstall_args;
pub use proven_args::ProvenArgs;
pub use reproduce_args::ReproduceArgs;
pub use run_args::RunArgs;
pub use show_args::ShowArgs;
pub use stats_args::StatsArgs;
pub use status_args::StatusArgs;
pub use uninstall_args::UninstallArgs;
pub use usage_error::UsageError;

#[cfg(test)]
mod claim_value_tests;
#[cfg(test)]
mod level_value_tests;
#[cfg(test)]
mod option_error_tests;
#[cfg(test)]
mod parse_args_tests;
#[cfg(test)]
mod parse_checks_tests;
#[cfg(test)]
mod parse_clean_tests;
#[cfg(test)]
mod parse_init_tests;
#[cfg(test)]
mod parse_learn_tests;
#[cfg(test)]
mod parse_install_args_tests;
#[cfg(test)]
mod parse_proven_tests;
#[cfg(test)]
mod parse_reproduce_tests;
#[cfg(test)]
mod parse_run_tests;
#[cfg(test)]
mod parse_show_tests;
#[cfg(test)]
mod parse_stats_tests;
#[cfg(test)]
mod time_value_tests;
#[cfg(test)]
mod parse_status_tests;
#[cfg(test)]
mod parse_uninstall_args_tests;
#[cfg(test)]
mod tolerance_value_tests;
