//! `summed_seconds`: the sum of the seconds a log's lines show.

/// The seconds `line_seconds` reads from each of `lines`, already without colour (`RunLog::plain_lines`), added up:
/// the builds in one log ran one after another (a rerun appends its own build), so the run's build time is their
/// sum. `None` when no line gave a value, so a log with nothing to read is never zero seconds.
pub(crate) fn summed_seconds(
    lines: impl IntoIterator<Item = String>,
    line_seconds: fn(&str) -> Option<f64>,
) -> Option<f64> {
    lines.into_iter().filter_map(|line| line_seconds(&line)).reduce(|sum, seconds| sum + seconds)
}
