use super::offline_cold_cache::offline_cold_cache;
use crate::text::RunLog;
use receipts::{Outcome, Verdict};
use std::ffi::OsStr;

/// What cargo 1.95 printed for a build with `--offline` and an empty cache.
const CARGO_OFFLINE: &str = "error: no matching package named `itoa` found\n\
location searched: crates.io index\n\
required by package `probe v0.1.0 (/tmp/req82d-probe/crate)`\n\
As a reminder, you're using offline mode (--offline) which can sometimes cause surprising resolution failures, \
if this error is too confusing you may wish to retry without `--offline`.\n";

const HTTP_OFFLINE: &str = "  \x1b[1mDownloading\x1b[0m crates\n\
  Attempting to make an HTTP request, but --offline was specified  \n";

#[test]
fn offline_cold_cache_breaks_a_run_cargo_could_not_fetch_for() {
    // (case, verdict in, reason in, log, cargo home, verdict out, reason out)
    let rows = [
        ("failed offline with a cargo home", Verdict::Failed, "1 failed", CARGO_OFFLINE, Some("/jin/cargo"),
            Verdict::Broken,
            "error: no matching package named `itoa` found; fill the cargo cache: CARGO_HOME=/jin/cargo cargo fetch"),
        ("http request offline, no error line", Verdict::Failed, "exit 101", HTTP_OFFLINE, Some("/jin/cargo"),
            Verdict::Broken,
            "Attempting to make an HTTP request, but --offline was specified; \
            fill the cargo cache: CARGO_HOME=/jin/cargo cargo fetch"),
        ("already broken keeps its reason", Verdict::Broken, "no test count", CARGO_OFFLINE, Some("/jin/cargo"),
            Verdict::Broken, "no test count; fill the cargo cache: CARGO_HOME=/jin/cargo cargo fetch"),
        ("an earlier hint is replaced", Verdict::Broken,
            "no test count; fill the cargo cache: CARGO_HOME=/old cargo fetch", CARGO_OFFLINE, Some("/jin/cargo"),
            Verdict::Broken, "no test count; fill the cargo cache: CARGO_HOME=/jin/cargo cargo fetch"),
        ("failed offline with no cargo home", Verdict::Failed, "1 failed", CARGO_OFFLINE, None, Verdict::Broken,
            "error: no matching package named `itoa` found; no CARGO_HOME, HOME or USERPROFILE is set"),
        ("a no-home hint is replaced", Verdict::Broken, "no test count; no CARGO_HOME, HOME or USERPROFILE is set",
            CARGO_OFFLINE, Some("/jin/cargo"), Verdict::Broken,
            "no test count; fill the cargo cache: CARGO_HOME=/jin/cargo cargo fetch"),
        ("proven unchanged", Verdict::Proven, "all passed", CARGO_OFFLINE, Some("/jin/cargo"),
            Verdict::Proven, "all passed"),
        ("failed without offline lines unchanged", Verdict::Failed, "1 failed",
            "error: no matching package named `itoa` found\n", Some("/jin/cargo"),
            Verdict::Failed, "1 failed"),
    ];
    for (label, verdict, reason, log, cargo_home, want_verdict, want_reason) in rows {
        let outcome = Outcome { verdict, reason: reason.to_owned(), exit_code: Some(101) };
        let got = offline_cold_cache(outcome, &RunLog::text(log), cargo_home.map(OsStr::new));
        let want = Outcome { verdict: want_verdict, reason: want_reason.to_owned(), exit_code: Some(101) };
        assert_eq!(got, want, "{label}");
    }
}
