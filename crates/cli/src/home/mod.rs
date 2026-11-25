//! home: the user's files ccjin reads and writes under HOME (the config switch and the savings log).
mod append_savings_log;
mod read_user_config;

pub use append_savings_log::append_savings_log;
pub use read_user_config::read_user_config;

#[cfg(test)]
mod integration;
