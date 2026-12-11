//! home: the user's files ccjin reads and writes: the config switch under HOME, and, in the state folder, the savings
//! log, the record of runs and MOOT-aware mode's moot-days and moot-paused.
mod append_state_log;
mod read_state_log;
mod read_user_config;
mod state_dir;

pub use append_state_log::append_state_log;
pub use read_state_log::read_state_log;
pub use read_user_config::read_user_config;
pub use state_dir::state_dir;

#[cfg(test)]
mod state_dir_tests;
#[cfg(test)]
mod integration;
