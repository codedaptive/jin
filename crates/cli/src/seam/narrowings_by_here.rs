//! narrowings_by_here: the checks of a `ccjin proven --here` call grouped by the narrowing each is asked under.
use checks::Check;
use receipts::Narrowing;
use std::collections::BTreeMap;

use super::narrowing_for::narrowing_for;

/// Each distinct `--here` narrowing among `checks` (`narrowing_for` on each check alone, at `max_age_ms`, `flaky_ok`
/// and `now_ms`) with the ids of the checks asked under it, in the order each narrowing is first met. Checks whose
/// tools are at the same versions share one, so the proof is asked once per distinct narrowing, not once per check.
pub(crate) fn narrowings_by_here(
    checks: &[Check],
    versions: &dyn Fn(&Check) -> BTreeMap<String, String>,
    max_age_ms: Option<u64>,
    flaky_ok: bool,
    now_ms: u64,
) -> Vec<(Narrowing, Vec<String>)> {
    let mut groups: Vec<(Narrowing, Vec<String>)> = Vec::new();
    for check in checks {
        let narrowing = narrowing_for(check, versions, true, max_age_ms, flaky_ok, now_ms);
        match groups.iter_mut().find(|(asked, _)| *asked == narrowing) {
            Some((_, ids)) => ids.push(check.id.clone()),
            None => groups.push((narrowing, vec![check.id.clone()])),
        }
    }
    groups
}
