//! The verdict a runner gives a run (spec s9).

// The small-files charter names a file after its one public symbol, so the folder and the type share a name.
#[allow(clippy::module_inception)]
mod verdict;
mod verdict_answers_later_runs;
mod verdict_label;

#[cfg(test)]
mod verdict_answers_later_runs_tests;
#[cfg(test)]
mod verdict_label_tests;

pub use verdict::Verdict;
