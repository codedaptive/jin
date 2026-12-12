//! One entry per test, as a runner reads it from a run's output.

mod place_slashes;
mod test_entry;
mod test_entry_new;
mod test_outcome;
mod test_time;

#[cfg(test)]
mod place_slashes_tests;
#[cfg(test)]
mod test_entry_new_tests;

pub(crate) use place_slashes::place_slashes;
pub use test_entry::TestEntry;
pub use test_outcome::TestOutcome;
pub use test_time::TestTime;
