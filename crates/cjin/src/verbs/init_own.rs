//! How many source files of its own zone each test file uses directly (ruling 63), for `cjin init`, asked of Ting in
//! bounded constant-weight batches, never one call per test file, and with calls bounded before the first is made
//! (ruling 70).
use super::init_codes::CodePlan;
use super::init_progress::Progress;
use cjin_ting_cli::CliTing;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// The most classes the zones are asked in: a ceiling on the questions whatever the repository (ruling 70).
const CLASSES: usize = 8;
/// Concurrent Ting queries in `init` measurement stages.
pub(crate) const WORKERS: usize = 8;

/// How the own-zone uses of the test files of `homes` (test file to its zone) will be asked: the zones with 2+
/// sources packed into conflict-free classes via DSATUR, with per-class filter bounds.
pub(crate) struct Asking {
    pub classes: Vec<Vec<String>>,
    pub filters: Vec<Vec<String>>,
    pub mixed: usize,
}

impl Asking {
    /// Packs zones of `homes` with at least two source files into conflict-free classes and bounds each class's filter
    /// count against that class's own source files.
    pub(crate) fn new(homes: &BTreeMap<String, String>, seen: &BTreeMap<String, BTreeSet<String>>,
        sources: &BTreeMap<String, Vec<String>>, others: &[String]) -> Self {
        let zones: BTreeSet<&String> = homes.values().filter(|z| sources.get(*z).map_or(0, Vec::len) >= 2).collect();
        let mut apart: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
        for (test, used) in seen {
            let Some(home) = homes.get(test).filter(|z| zones.contains(z)) else { continue };
            for zone in used.iter().filter(|z| *z != home && zones.contains(z)) {
                apart.entry(home).or_default().insert(zone);
                apart.entry(zone).or_default().insert(home);
            }
        }
        let mut classes: Vec<Vec<String>> = Vec::new();
        let mut class_of: BTreeMap<&String, usize> = BTreeMap::new();
        let mut left: BTreeSet<&String> = zones.clone();
        while let Some(&zone) = left.iter().max_by_key(|&&z| {
            let sat = apart.get(z).map_or(0, |a| a.iter().filter_map(|n| class_of.get(n)).collect::<BTreeSet<_>>().len());
            (sat, apart.get(z).map_or(0, BTreeSet::len), sources.get(z).map_or(0, Vec::len))
        }) {
            left.remove(zone);
            let clash = |class: &Vec<String>| class.iter().filter(|z| apart.get(zone).is_some_and(|a| a.contains(z))).count();
            let at = match classes.iter().position(|class| clash(class) == 0) {
                Some(at) => at,
                None if classes.len() < CLASSES => { classes.push(Vec::new()); classes.len() - 1 }
                None => (0..classes.len()).min_by_key(|at| clash(&classes[*at])).unwrap_or(0),
            };
            classes[at].push(zone.clone());
            class_of.insert(zone, at);
        }
        let mixed = seen.iter().filter(|(test, used)| homes.get(*test).is_some_and(|home| {
            used.iter().any(|z| z != home && class_of.get(z).is_some() && class_of.get(z) == class_of.get(home))
        })).count();
        let global = cjin_ting_cli::named_filters(&super::init_filter::name_filter(&homes.keys().collect(), others));
        let filters = classes.iter().map(|class| {
            let wanted: BTreeSet<&String> = homes.iter().filter(|(_, z)| class.contains(z)).map(|(t, _)| t).collect();
            let class_sources: Vec<String> = class.iter().filter_map(|z| sources.get(z)).flatten().cloned().collect();
            let local = cjin_ting_cli::named_filters(&super::init_filter::name_filter(&wanted, &class_sources));
            if local.len() <= global.len() { local } else { global.clone() }
        }).collect();
        Asking { classes, filters, mixed }
    }

    /// The Ting calls the counting makes, at most: one constant-weight code length per class times its filter count.
    pub(crate) fn calls(&self, sources: &BTreeMap<String, Vec<String>>) -> usize {
        self.classes.iter().zip(&self.filters)
            .map(|(class, filters)| CodePlan::new(widest(class, sources)).len * filters.len())
            .sum()
    }
}

fn widest(class: &[String], sources: &BTreeMap<String, Vec<String>>) -> usize {
    class.iter().map(|zone| sources.get(zone).map_or(0, Vec::len)).max().unwrap_or(0)
}

/// For each test file of `homes`, how many source files of its own zone (`sources`) it uses directly, as Ting's direct
/// dependents say: 0 (left out), 1, or 2 for two or more. Each zone uses the lowest weight fitting its source count
/// within its class's query budget, builds a per-query filter, and runs across `WORKERS` threads largest-first.
pub(crate) fn own_uses(ting: &CliTing, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>,
    asking: &Asking, progress: &Progress) -> Result<BTreeMap<String, usize>, String> {
    let mut zone_weight: BTreeMap<&str, usize> = BTreeMap::new();
    let mut jobs: Vec<(usize, Vec<String>, Vec<String>)> = Vec::new();
    for (ci, class) in asking.classes.iter().enumerate() {
        let plan = CodePlan::new(widest(class, sources));
        let wanted: BTreeSet<&String> = homes.iter().filter(|(_, z)| class.contains(z)).map(|(t, _)| t).collect();
        let mut by_q: Vec<Vec<String>> = vec![Vec::new(); plan.len];
        for zone in class {
            let Some(own) = sources.get(zone) else { continue };
            let zplan = plan.for_zone(own.len());
            zone_weight.insert(zone.as_str(), zplan.weight);
            let mut ordered: Vec<&String> = own.iter().collect();
            ordered.sort_by_key(|f| (!cjin_cases::is_test_module_file(f), *f));
            for (q, idxs) in zplan.buckets(ordered.len()).into_iter().enumerate() {
                by_q[q].extend(idxs.into_iter().map(|i| ordered[i].clone()));
            }
        }
        for files in by_q.into_iter().filter(|f| !f.is_empty()) {
            let per_q = cjin_ting_cli::named_filters(&super::init_filter::name_filter(&wanted, &files));
            let filters = if per_q.len() <= asking.filters[ci].len() { per_q } else { asking.filters[ci].clone() };
            jobs.push((ci, files, filters));
        }
    }
    jobs.sort_by_key(|(_, files, _)| std::cmp::Reverse(files.len()));
    let queue = Mutex::new(jobs.into_iter());
    let hits: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());
    let err: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..WORKERS.min(1.max(asking.classes.len() * 8)) {
            scope.spawn(|| loop {
                if err.lock().unwrap_or_else(|e| e.into_inner()).is_some() { break; }
                let Some((ci, files, filters)) = queue.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
                match users(ting, &files, &filters, progress) {
                    Ok(found) => {
                        let mut map = hits.lock().unwrap_or_else(|e| e.into_inner());
                        for u in found.into_iter().filter(|f| homes.get(f).is_some_and(|z| asking.classes[ci].contains(z))) { *map.entry(u).or_default() += 1; }
                    }
                    Err(e) => { *err.lock().unwrap_or_else(|e| e.into_inner()) = Some(e); break; }
                }
            });
        }
    });
    if let Some(e) = err.into_inner().unwrap_or_else(|e| e.into_inner()) { return Err(e); }
    Ok(hits.into_inner().unwrap_or_else(|e| e.into_inner()).into_iter().map(|(test, count)| {
        let w = homes.get(&test).and_then(|z| zone_weight.get(z.as_str())).copied().unwrap_or(1);
        (test, if count > w { 2 } else { 1 })
    }).collect())
}

/// Upper bound on counting calls before Ting has been asked anything (ruling 70).
pub(crate) fn most_calls(zones: &[cjin_cases::ZoneConfig], files: &[String], tests: &BTreeSet<String>, missing: &BTreeSet<String>, others: &[String]) -> usize {
    let widest = zones.iter().map(|z| files.iter().filter(|f| !tests.contains(*f) && z.paths.iter().any(|p| cjin_cases::path_within(p, f))).count()).max().unwrap_or(0);
    CLASSES * CodePlan::new(widest).len * cjin_ting_cli::named_filters(&super::init_filter::name_filter(&missing.iter().collect(), others)).len()
}

/// The files `filters` match that use a file of `files` directly, as Ting says: one call per filter, each counted.
fn users(ting: &CliTing, files: &[String], filters: &[String], progress: &Progress) -> Result<Vec<String>, String> {
    if files.is_empty() { return Ok(Vec::new()); }
    progress.allow(filters.len())?;
    let (reach, calls) = ting.dependents_named(files, filters).map_err(|e| format!("3:{e}"))?;
    progress.asked(calls);
    let stops = reach.stops();
    if !stops.is_empty() { return Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync, then cjin init again.", stops.join("; "))); }
    Ok(reach.tests.into_keys().collect())
}
