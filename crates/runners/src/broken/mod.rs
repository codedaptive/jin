//! Finding the phrase in a run's output that says the run broke.

mod find_broken;

#[cfg(test)]
mod find_broken_tests;

pub use find_broken::find_broken;
