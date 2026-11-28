//! `BuildSeconds`: the runner's reading of a run's build time.
//!
//! No sibling unit tests: a type alias holds no logic.

/// The build seconds the run's whole log shows (spec s7 and s11's build time, kept apart from test time; not a
/// duty of spec s10); `None` when the log shows none.
pub(crate) type BuildSeconds = fn(output: &str) -> Option<f64>;
