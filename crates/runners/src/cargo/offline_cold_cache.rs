//! `offline_cold_cache`: a cargo run that failed only because cargo was offline with a cold cache is broken.
//!
//! Pure: the caller gives the outcome, the log and the cargo home. Sibling unit tests in
//! `offline_cold_cache_tests.rs`. The cargo reader (`cargo_verdict`) and reproduce both use it, proved by
//! `tests/run_check/scripted_cargo.rs` and `tests/run_check/reproduce.rs`.

use std::ffi::OsStr;

use receipts::{Outcome, Verdict};

use crate::text::RunLog;

/// What cargo prints when it is offline and what it needs is not in its cache, matched ignoring case.
const OFFLINE_MARKS: [&str; 2] = ["you're using offline mode", "but --offline was specified"];

/// What starts the hint this rule appends to a reason.
const HINT: &str = "; fill the cargo cache: ";

/// The `outcome` of a cargo run, made `broken` when the run failed because cargo was offline: a check whose
/// environment forbids the network (`CARGO_NET_OFFLINE`, `--offline`) cannot build on a cold cargo cache, so its
/// run says nothing about the code; it broke (spec s9, s10 for the cargo reader; spec s14, "the second run hung or
/// broke", for reproduce).
///
/// An outcome that is neither `failed` nor `broken`, or whose `log` has no line (colour stripped) holding one of
/// cargo's offline messages, is returned unchanged. Otherwise the verdict is `broken` and the exit code kept; the
/// reason is the outcome's own when it was already `broken`, else the log's first line starting with `error:`, else
/// its first offline line, trimmed, and ends with how to fill the `cargo_home` cache:
/// `; fill the cargo cache: CARGO_HOME=<cargo_home> cargo fetch`. A `broken` reason that already ends with such a
/// hint (the cargo reader's, before reproduce names the cargo home its run used) has it replaced from its last
/// `; fill the cargo cache: `, never doubled.
pub(crate) fn offline_cold_cache(outcome: Outcome, log: &RunLog<'_>, cargo_home: &OsStr) -> Outcome {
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
        Verdict::Broken => without_hint(outcome.reason),
        _ => first_error.unwrap_or(offline_line),
    };
    reason.push_str(&format!("{HINT}CARGO_HOME={} cargo fetch", cargo_home.to_string_lossy()));
    Outcome { verdict: Verdict::Broken, reason, exit_code: outcome.exit_code }
}

/// `reason` cut before its last hint that ends it (`; fill the cargo cache: CARGO_HOME=... cargo fetch`).
fn without_hint(mut reason: String) -> String {
    if let Some(start) = reason.rfind(HINT).filter(|_| reason.ends_with(" cargo fetch")) {
        reason.truncate(start);
    }
    reason
}
