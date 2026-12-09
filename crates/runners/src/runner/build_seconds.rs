//! `BuildSeconds`: the runner's reading of a run's build time.
//!
//! No sibling unit tests: a type alias holds no logic.

use crate::text::RunLog;

/// The build seconds the run's log shows, read line by line (spec s7 and s11's build time, kept apart from test
/// time; not a duty of spec s10); `None` when the log shows none.
pub(crate) type BuildSeconds = fn(log: &RunLog<'_>) -> Option<f64>;
