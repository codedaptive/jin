//! The `command` kind: a check whose exit code is its verdict (spec s10).

mod command_verdict;

#[cfg(test)]
mod command_verdict_tests;

pub use command_verdict::command_verdict;
