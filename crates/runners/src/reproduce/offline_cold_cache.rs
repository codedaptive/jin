//! `offline_cold_cache`: a reproduced run that failed only because cargo was offline with a cold cache is broken.
//!
//! Pure: the caller gives the outcome, the log and the cargo home. Sibling unit tests in
//! `offline_cold_cache_tests.rs`; the reproduce run's use of it is proved by `tests/run_check/reproduce.rs`.

use std::ffi::OsStr;

use receipts::{Outcome, Verdict};

use crate::text::RunLog;

/// What cargo prints when it is offline and what it needs is not in its cache, matched ignoring case.
const OFFLINE_MARKS: [&str; 2] = ["you're using offline mode", "but --offline was specified"];

/// The `outcome` of a reproduced run, made `broken` when the run failed because cargo was offline: a check whose
/// environment forbids the network (`CARGO_NET_OFFLINE`, `--offline`) cannot build on a cold cargo cache, so its
/// run says nothing about the code; it broke (spec s14, "the second run hung or broke").
///
/// An outcome that is neither `failed` nor `broken`, or whose `log` has no line (colour stripped) holding one of
/// cargo's offline messages, is returned unchanged. Otherwise the verdict is `broken` and the exit code kept; the
/// reason is the outcome's own when it was already `broken`, else the log's first line starting with `error:`, else
/// its first offline line, trimmed. With a `cargo_home`, the reason ends with how to fill that cache:
/// `; fill the cargo cache: CARGO_HOME=<cargo_home> cargo fetch`.
pub(crate) fn offline_cold_cache(outcome: Outcome, log: &RunLog<'_>, cargo_home: Option<&OsStr>) -> Outcome {
    if !matches!(outcome.verdict, Verdict::Failed | Verdict::Broken) {
        return outcome;
    }
    let mut first_error = None;
    let mut first_offline = None;
    for line in log.plain_lines() {
        let line = line.trim();
        if first_error.is_none() && line.starts_with("error:") {
            first_error = Some(line.to_owned());
        }
        let lower = line.to_lowercase();
        if first_offline.is_none() && OFFLINE_MARKS.iter().any(|mark| lower.contains(mark)) {
            first_offline = Some(line.to_owned());
        }
    }
    let Some(offline_line) = first_offline else {
        return outcome;
    };
    let mut reason = match outcome.verdict {
        Verdict::Broken => outcome.reason,
        _ => first_error.unwrap_or(offline_line),
    };
    if let Some(home) = cargo_home {
        reason.push_str(&format!("; fill the cargo cache: CARGO_HOME={} cargo fetch", home.to_string_lossy()));
    }
    Outcome { verdict: Verdict::Broken, reason, exit_code: outcome.exit_code }
}
