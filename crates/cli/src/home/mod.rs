//! home: the user's files ccjin reads and writes: the config switch under HOME, and the savings log and the record
//! of runs in the state folder.
mod append_state_log;
mod read_runs_log;
mod read_user_config;
mod state_dir;

pub use append_state_log::append_state_log;
pub use read_runs_log::read_runs_log;
pub use read_user_config::read_user_config;
pub use state_dir::state_dir;

#[cfg(test)]
mod state_dir_tests;
#[cfg(test)]
mod integration;
