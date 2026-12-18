//! How many source files of its own zone each test file uses directly (ruling 63), for `cjin init`, asked of Ting in
//! a number of questions that grows with the logarithm of the largest zone, never with the number of test files, each
//! question one call however many test files it counts, and the calls fixed before the first is made (ruling 70).
use super::init_progress::Progress;
use cjin_ting_cli::CliTing;
use std::collections::{BTreeMap, BTreeSet};

/// The most classes the zones are asked in: a ceiling on the questions whatever the repository (ruling 70).
const CLASSES: usize = 8;

/// How the own-zone uses of the test files of `homes` (test file to its zone) will be asked: the zones in classes, no
/// zone in a class whose files a test of another zone of the class was seen to use (`seen`: test file to the other
/// zones Ting says it uses, which its package's dependencies rule out); each class asked once per side of each bit of
/// its zones' source numbers, one call per filter. `mixed` counts the tests that share a class with a zone they were
/// seen to use because the zones needed more than `CLASSES` classes: a use bound by name only may count for them.
pub(crate) struct Asking {
    pub classes: Vec<Vec<String>>,
    pub filters: Vec<String>,
    pub mixed: usize,
}

impl Asking {
    /// The zones of `homes` in classes and the filter naming their test files, `others` being every file that is not
    /// a test file.
    pub(crate) fn new(homes: &BTreeMap<String, String>, seen: &BTreeMap<String, BTreeSet<String>>, others: &[String]) -> Self {
        let zones: BTreeSet<&String> = homes.values().collect();
        let mut apart: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
        for (test, used) in seen {
            let Some(home) = homes.get(test) else { continue };
            for zone in used.iter().filter(|z| *z != home && zones.contains(z)) {
                apart.entry(home).or_default().insert(zone);
                apart.entry(zone).or_default().insert(home);
            }
        }
        let mut order: Vec<&String> = zones.iter().copied().collect();
        order.sort_by_key(|z| std::cmp::Reverse(apart.get(z).map_or(0, BTreeSet::len)));
        let mut classes: Vec<Vec<String>> = Vec::new();
        for zone in order {
            let clash = |class: &Vec<String>| class.iter().filter(|z| apart.get(zone).is_some_and(|a| a.contains(z))).count();
            let at = match classes.iter().position(|class| clash(class) == 0) {
                Some(at) => at,
                None if classes.len() < CLASSES => {
                    classes.push(Vec::new());
                    classes.len() - 1
                }
                None => (0..classes.len()).min_by_key(|at| clash(&classes[*at])).unwrap_or(0),
            };
            classes[at].push(zone.clone());
        }
        let class_of: BTreeMap<&String, usize> = classes.iter().enumerate().flat_map(|(at, c)| c.iter().map(move |z| (z, at))).collect();
        let mixed = seen.iter().filter(|(test, used)| homes.get(*test).is_some_and(|home| {
            used.iter().any(|z| z != home && class_of.get(z).is_some() && class_of.get(z) == class_of.get(home))
        })).count();
        let wanted: BTreeSet<&String> = homes.keys().collect();
        let filters = cjin_ting_cli::named_filters(&super::init_filter::name_filter(&wanted, others));
        Asking { classes, filters, mixed }
    }

    /// The Ting calls the counting makes, at most: two per bit of each class's widest zone, one per filter.
    pub(crate) fn calls(&self, sources: &BTreeMap<String, Vec<String>>) -> usize {
        self.classes.iter().map(|class| 2 * bits(widest(class, sources)) * self.filters.len()).sum()
    }
}

fn widest(class: &[String], sources: &BTreeMap<String, Vec<String>>) -> usize {
    class.iter().map(|zone| sources.get(zone).map_or(0, Vec::len)).max().unwrap_or(0)
}

fn bits(widest: usize) -> usize {
    if widest == 0 { 0 } else { (usize::BITS - widest.saturating_sub(1).leading_zeros()).max(1) as usize }
}

/// For each test file of `homes`, how many source files of its own zone (`sources`: zone to its files that are not test
/// files) it uses directly, as Ting's direct dependents say: 0 (left out), 1, or 2 for two or more. Each zone's sources
/// are numbered; each class of `asking` is asked twice for each bit of those numbers, once for the sources of its zones
/// whose number has the bit set and once for those whose number has it clear. A test found on both sides of a bit uses
/// two sources; found on one side of every bit, one. Exactly `asking.calls(sources)` calls, never more.
pub(crate) fn own_uses(ting: &CliTing, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>, asking: &Asking,
    progress: &Progress) -> Result<BTreeMap<String, usize>, String> {
    let mut out = BTreeMap::new();
    for class in &asking.classes {
        let width = bits(widest(class, sources));
        let mut sides: BTreeMap<String, Vec<[bool; 2]>> = BTreeMap::new();
        for bit in 0..width {
            for side in 0..2 {
                let files: Vec<String> = class.iter().filter_map(|zone| sources.get(zone)).flat_map(|own| {
                    own.iter().enumerate().filter(|(n, _)| (n >> bit) & 1 == side).map(|(_, f)| f.clone())
                }).collect();
                let users = users(ting, &files, &asking.filters, progress)?;
                for user in users.into_iter().filter(|f| homes.get(f).is_some_and(|z| class.contains(z))) {
                    sides.entry(user).or_insert_with(|| vec![[false; 2]; width])[bit][side] = true;
                }
            }
        }
        out.extend(sides.into_iter().map(|(test, seen)| (test, if seen.iter().any(|s| s[0] && s[1]) { 2 } else { 1 })));
    }
    Ok(out)
}

/// The most calls counting can make before Ting has been asked anything: `CLASSES` classes, two questions per bit of
/// the widest zone, each question one call per filter naming every test file in `missing` (`tests` and `others` split
/// `files`).
pub(crate) fn most_calls(zones: &[cjin_cases::ZoneConfig], files: &[String], tests: &BTreeSet<String>, missing: &BTreeSet<String>,
    others: &[String]) -> usize {
    let widest = zones.iter().map(|z| files.iter().filter(|f| !tests.contains(*f) && z.paths.iter().any(|p| cjin_cases::path_within(p, f))).count())
        .max().unwrap_or(0);
    let filters = cjin_ting_cli::named_filters(&super::init_filter::name_filter(&missing.iter().collect(), others)).len();
    CLASSES * 2 * bits(widest) * filters
}

/// The files `filters` match that use a file of `files` directly, as Ting says: one call per filter, each counted.
fn users(ting: &CliTing, files: &[String], filters: &[String], progress: &Progress) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    progress.allow(filters.len())?;
    let (reach, calls) = ting.dependents_named(files, filters).map_err(crate::ting_refusal::ting_refusal)?;
    progress.asked(calls);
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
    let mut kept: BTreeSet<String> = BTreeSet::new();
    for path in named {
        let mut up = path.as_str();
        let mut inside = kept.contains(up);
        while let Some((folder, _)) = up.rsplit_once('/').filter(|_| !inside) {
            inside = kept.contains(folder);
            up = folder;
        }
        if !inside {
            kept.insert(path.clone());
            out.push(path);
        }
    }
    out
}
