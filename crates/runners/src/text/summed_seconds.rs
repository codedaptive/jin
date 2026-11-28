//! `summed_seconds`: the sum of the seconds a log's lines show.

use super::strip_colour::strip_colour;

/// The seconds `line_seconds` reads from each line of `output`, colour stripped first, added up: the builds in one
/// log ran one after another (a rerun appends its own build), so the run's build time is their sum. `None` when no
/// line gave a value, so a log with nothing to read is never zero seconds.
pub(crate) fn summed_seconds(output: &str, line_seconds: fn(&str) -> Option<f64>) -> Option<f64> {
    strip_colour(output).lines().filter_map(line_seconds).reduce(|sum, seconds| sum + seconds)
}
