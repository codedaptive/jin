//! How many source files of its own zone each test file uses directly (ruling 63), for `cjin init`.
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::collections::{BTreeMap, BTreeSet};

/// How many zones are measured at once.
const AT_ONCE: usize = 8;

/// For each test file of `tests`, by the zone it is in or placed in (`homes`: test file to zone), how many source
/// files of that zone (`sources`: zone to its files that are not test files) it uses directly, as Ting's direct
/// dependents say: 0, 1, or 2 for two or more. The sources are halved until each test's count is told, so Ting is
/// asked about a source file alone only when a test still needs it; zones are asked about side by side.
pub(crate) fn own_uses(ting: &CliTing, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>)
    -> Result<BTreeMap<String, usize>, String> {
    let mut by_zone: BTreeMap<&String, Vec<String>> = BTreeMap::new();
    for (test, zone) in homes {
        by_zone.entry(zone).or_default().push(test.clone());
    }
    let zones: Vec<(&String, Vec<String>)> = by_zone.into_iter().collect();
    let mut out = BTreeMap::new();
    for batch in zones.chunks(AT_ONCE) {
        let answers: Vec<Result<BTreeMap<String, usize>, String>> = std::thread::scope(|scope| {
            let work: Vec<_> = batch.iter().map(|(zone, tests)| {
                let own = sources.get(*zone).cloned().unwrap_or_default();
                scope.spawn(move || count(ting, &own, tests))
            }).collect();
            work.into_iter().map(|w| w.join().unwrap_or_else(|_| Err("4:measuring a zone's tests failed".into()))).collect()
        });
        for answer in answers {
            out.extend(answer?);
        }
    }
    Ok(out)
}

/// How many of `sources` each of `among` uses directly, counted up to 2.
fn count(ting: &CliTing, sources: &[String], among: &[String]) -> Result<BTreeMap<String, usize>, String> {
    if sources.is_empty() || among.is_empty() {
        return Ok(BTreeMap::new());
    }
    let reach = ting.dependents(sources, among).map_err(|e| format!("3:{e}"))?;
    let stops = reach.stops();
    if !stops.is_empty() {
        return Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync, then cjin init again.", stops.join("; ")));
    }
    let wanted: BTreeSet<&String> = among.iter().collect();
    let users: Vec<String> = reach.tests.into_keys().filter(|t| wanted.contains(t)).collect();
    if users.is_empty() {
        return Ok(BTreeMap::new());
    }
    if sources.len() == 1 {
        return Ok(users.into_iter().map(|t| (t, 1)).collect());
    }
    let (first, second) = sources.split_at(sources.len() / 2);
    let mut counts = count(ting, first, &users)?;
    let open: Vec<String> = users.iter().filter(|t| counts.get(*t).copied().unwrap_or(0) < 2).cloned().collect();
    for (test, n) in count(ting, second, &open)? {
        let total = counts.entry(test).or_insert(0);
        *total = (*total + n).min(2);
    }
    Ok(counts)
}
