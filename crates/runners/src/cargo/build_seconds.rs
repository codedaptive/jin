//! `build_seconds`: the build time cargo's `Finished` lines show.

use crate::text::{summed_seconds, RunLog};

/// The seconds of every `Finished ... target(s) in <time>` line in a cargo run's log, colour stripped, added up
/// (`summed_seconds`); `None` when there is none, as for a build that failed or a run killed before its build ended.
/// A test's own output that starts with `Finished` but has no ` target(s) in ` is not a build. Reads both of
/// cargo's wordings, `Finished test [...] target(s) in <time>` and `Finished \`test\` profile [...] target(s) in
/// <time>`, and both forms of the time: `0.52s`, and `1m 03s`, the form assumed for 60 seconds and over (no captured
/// output shows it).
pub(crate) fn build_seconds(log: &RunLog<'_>) -> Option<f64> {
    summed_seconds(log.plain_lines(), finished_seconds)
}

/// The seconds of one line that starts, after its indent, with `Finished ` and ends with ` target(s) in <time>`.
fn finished_seconds(line: &str) -> Option<f64> {
    let (_, time) = line.trim_start().strip_prefix("Finished ")?.rsplit_once(" target(s) in ")?;
    let seconds = |text: &str| text.strip_suffix('s')?.parse::<f64>().ok();
    match time.trim_end().split_once("m ") {
        Some((minutes, rest)) => Some(minutes.parse::<f64>().ok()? * 60.0 + seconds(rest)?),
        None => seconds(time.trim_end()),
    }
}
