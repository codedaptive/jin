//! One entry per test, as a runner reads it from a run's output.

mod test_entry;
mod test_entry_new;
mod test_outcome;

#[cfg(test)]
mod test_entry_new_tests;

pub use test_entry::TestEntry;
pub use test_outcome::TestOutcome;
