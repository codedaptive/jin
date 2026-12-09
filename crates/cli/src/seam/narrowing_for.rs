//! narrowing_for: what a `ccjin status` or `ccjin proven` call narrows one check's answer by (spec s12, what a
//! caller can narrow).
use checks::Check;
use receipts::{Here, Narrowing};
use std::collections::BTreeMap;

/// The narrowing `check` is asked under at `now_ms`: `--max-age` as `max_age_ms`, `--flaky-ok` as `flaky_ok`, and
/// when `here` this machine's platform with the tools `check` uses at the versions `versions` gives for it, so a
/// receipt of the check counts as made here by that check's own tools alone. Without `here`, `versions` is never
/// asked. A receipt without a valid signature by the build that made it is refused by receipts' lookup, whatever this
/// narrowing, and shadows an older receipt of its key and platform; any build counts (`build` stays `None`).
pub(crate) fn narrowing_for(
    check: &Check,
    versions: &dyn Fn(&Check) -> BTreeMap<String, String>,
    here: bool,
    max_age_ms: Option<u64>,
    flaky_ok: bool,
    now_ms: u64,
) -> Narrowing {
    let here = here.then(|| Here { platform: receipts::current_platform(), tools: versions(check) });
    Narrowing { here, max_age_ms, now_ms, flaky_ok, ..Default::default() }
}
