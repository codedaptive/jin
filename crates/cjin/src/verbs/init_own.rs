//! How many source files of its own zone each test file uses directly (ruling 63), for `cjin init`, asked of Ting in
//! a number of batches that grows with the logarithm of the largest zone, never with the number of test files
//! (ruling 70).
use super::init_progress::Progress;
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::collections::{BTreeMap, BTreeSet};

/// For each test file of `homes` (test file to the zone it is in or placed in), how many source files of that zone
/// (`sources`: zone to its files that are not test files) it uses directly, as Ting's direct dependents say: 0 (left
/// out), 1, or 2 for two or more. Each zone's sources are numbered; for each bit of those numbers Ting is asked twice,
/// once for the sources of every zone whose number has the bit set and once for those whose number has it clear. A test
/// found on both sides of a bit uses two sources; found on one side of every bit, one. A test that also uses another
/// zone's files (`foreign`) could be found through them, so its zone alone is asked again the same way. `others` are the
/// files that are not test files: no question names a folder holding one.
pub(crate) fn own_uses(ting: &CliTing, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>,
    foreign: &BTreeSet<String>, others: &[String], progress: &Progress) -> Result<BTreeMap<String, usize>, String> {
    let mut out = count(ting, homes, sources, others, progress)?;
    let mut again: BTreeMap<&String, BTreeMap<String, String>> = BTreeMap::new();
    for (test, zone) in homes.iter().filter(|(test, _)| foreign.contains(*test)) {
        again.entry(zone).or_default().insert(test.clone(), zone.clone());
    }
    for (zone, tests) in again {
        let own: BTreeMap<String, Vec<String>> = sources.get(zone).map(|s| (zone.clone(), s.clone())).into_iter().collect();
        let counted = count(ting, &tests, &own, others, progress)?;
        for test in tests.keys() {
            match counted.get(test) {
                Some(n) => out.insert(test.clone(), *n),
                None => out.remove(test),
            };
        }
    }
    Ok(out)
}

/// The counts of `own_uses` for `homes`, every zone of `sources` asked at once.
fn count(ting: &CliTing, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>, others: &[String],
    progress: &Progress) -> Result<BTreeMap<String, usize>, String> {
    let zones: BTreeSet<&String> = homes.values().collect();
    let sources: Vec<&Vec<String>> = sources.iter().filter(|(zone, _)| zones.contains(zone)).map(|(_, own)| own).collect();
    let widest = sources.iter().map(|own| own.len()).max().unwrap_or(0);
    if homes.is_empty() || widest == 0 {
        return Ok(BTreeMap::new());
    }
    let among = folders(homes.keys(), others.iter());
    let bits = (usize::BITS - widest.saturating_sub(1).leading_zeros()).max(1) as usize;
    let mut sides: BTreeMap<String, Vec<[bool; 2]>> = BTreeMap::new();
    for bit in 0..bits {
        for side in 0..2 {
            let files: Vec<String> = sources.iter()
                .flat_map(|own| own.iter().enumerate().filter(|(n, _)| (n >> bit) & 1 == side).map(|(_, f)| f.clone()))
                .collect();
            for user in users(ting, &files, &among, progress)?.into_iter().filter(|f| homes.contains_key(f)) {
                sides.entry(user).or_insert_with(|| vec![[false; 2]; bits])[bit][side] = true;
            }
        }
    }
    Ok(sides.into_iter().map(|(test, seen)| (test, if seen.iter().any(|s| s[0] && s[1]) { 2 } else { 1 })).collect())
}

/// The files under `among` that use a file of `files` directly, as Ting says.
fn users(ting: &CliTing, files: &[String], among: &[String], progress: &Progress) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let reach = ting.dependents(files, among).map_err(|e| format!("3:{e}"))?;
    progress.asked();
    let stops = reach.stops();
    if !stops.is_empty() {
        return Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync, then cjin init again.", stops.join("; ")));
    }
    Ok(reach.tests.into_keys().collect())
}

/// The fewest paths that name every file of `wanted` and no file of `others`: each wanted file's highest folder holding
/// no file of `others` (the file itself when its own folder holds one), none inside another. A question then names a
/// few folders in place of thousands of files, and never a file it asks about, which Ting would count as found and
/// walk no further from; what Ting finds there is kept to the files wanted.
pub(crate) fn folders<'a>(wanted: impl Iterator<Item = &'a String>, others: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut dirty: BTreeSet<&str> = BTreeSet::new();
    for file in others {
        let mut path = file.as_str();
        while let Some((up, _)) = path.rsplit_once('/') {
            if !dirty.insert(up) {
                break;
            }
            path = up;
        }
    }
    let mut named: BTreeSet<String> = BTreeSet::new();
    for file in wanted {
        let (mut best, mut path) = (file.as_str(), file.as_str());
        while let Some((up, _)) = path.rsplit_once('/') {
            if dirty.contains(up) {
                break;
            }
            best = up;
            path = up;
        }
        named.insert(best.to_string());
    }
    let mut out: Vec<String> = Vec::new();
    for path in named {
        if !out.iter().any(|kept| cjin_cases::path_within(kept, &path)) {
            out.push(path);
        }
    }
    out
}
