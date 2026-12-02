//! Whether a process is still alive, for start marks.

mod process_alive;

pub use process_alive::process_alive;

// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "process_alive_tests.rs"]
mod process_alive_integration;
