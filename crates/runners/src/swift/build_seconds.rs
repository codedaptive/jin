//! `build_seconds`: the build time SwiftPM's `Build complete!` lines show.

use crate::text::{summed_seconds, RunLog};

/// The seconds of every `Build complete! (<N> sec)` line in a `swift test` run's log, colour stripped, added
/// up (`summed_seconds`); `None` when there is none, as for a build that failed.
pub(crate) fn build_seconds(log: &RunLog<'_>) -> Option<f64> {
    summed_seconds(log.plain_lines(), complete_seconds)
}

/// The seconds of one line that is, after its indent, `Build complete! (<N> sec)`.
fn complete_seconds(line: &str) -> Option<f64> {
    line.trim_start().strip_prefix("Build complete! (")?.trim_end().strip_suffix(" sec)")?.parse().ok()
}
