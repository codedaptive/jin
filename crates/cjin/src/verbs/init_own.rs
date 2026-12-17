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
pub(crate) const WORKERS: usize = 6;

/// How the own-zone uses of the test files of `homes` (test file to its zone) will be asked: the zones with 2+
/// sources in classes, no zone in a class whose files a test of another zone of the class was seen to use (`seen`),
/// each class with its own filter against only its own sources.
pub(crate) struct Asking {
    pub classes: Vec<Vec<String>>,
    pub filters: Vec<Vec<String>>,
    pub mixed: usize,
}

impl Asking {
    /// Packs zones of `homes` with at least two source files into conflict-free classes and builds one compact filter
    /// list per class against that class's own source files.
    pub(crate) fn new(
        homes: &BTreeMap<String, String>,
        seen: &BTreeMap<String, BTreeSet<String>>,
        sources: &BTreeMap<String, Vec<String>>,
        others: &[String],
    ) -> Self {
        let zones: BTreeSet<&String> = homes.values().filter(|z| sources.get(*z).map_or(0, Vec::len) >= 2).collect();
        let mut apart: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
        for (test, used) in seen {
            let Some(home) = homes.get(test).filter(|z| zones.contains(z)) else { continue };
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
/// dependents say: 0 (left out), 1, or 2 for two or more. Runs the constant-weight queries across `WORKERS` threads.
pub(crate) fn own_uses(ting: &CliTing, homes: &BTreeMap<String, String>, sources: &BTreeMap<String, Vec<String>>, asking: &Asking,
    progress: &Progress) -> Result<BTreeMap<String, usize>, String> {
    let plans: Vec<CodePlan> = asking.classes.iter().map(|c| CodePlan::new(widest(c, sources))).collect();
    let mut jobs: Vec<(usize, Vec<String>)> = Vec::new();
    for (ci, (class, plan)) in asking.classes.iter().zip(&plans).enumerate() {
        let mut by_q: Vec<Vec<String>> = vec![Vec::new(); plan.len];
        for zone in class {
            let Some(own) = sources.get(zone) else { continue };
            for (q, idxs) in plan.buckets(own.len()).into_iter().enumerate() {
                by_q[q].extend(idxs.into_iter().map(|i| own[i].clone()));
            }
        }
        for files in by_q.into_iter().filter(|f| !f.is_empty()) {
            jobs.push((ci, files));
        }
    }
    let queue = Mutex::new(jobs.into_iter());
    let hits: Mutex<BTreeMap<(usize, String), usize>> = Mutex::new(BTreeMap::new());
    let err: Mutex<Option<String>> = Mutex::new(None);
    let workers = WORKERS.min(plans.iter().map(|p| p.len).sum::<usize>().max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                if err.lock().unwrap_or_else(|e| e.into_inner()).is_some() { break; }
                let Some((ci, files)) = queue.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
                match users(ting, &files, &asking.filters[ci], progress) {
                    Ok(found) => {
                        let mut map = hits.lock().unwrap_or_else(|e| e.into_inner());
                        for user in found.into_iter().filter(|f| homes.get(f).is_some_and(|z| asking.classes[ci].contains(z))) {
                            *map.entry((ci, user)).or_default() += 1;
                        }
                    }
                    Err(e) => {
                        *err.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
                        break;
                    }
                }
            });
        }
    });
    if let Some(e) = err.into_inner().unwrap_or_else(|e| e.into_inner()) {
        return Err(e);
    }
    let mut out = BTreeMap::new();
    for ((ci, test), count) in hits.into_inner().unwrap_or_else(|e| e.into_inner()) {
        out.insert(test, if count > plans[ci].weight { 2 } else { 1 });
    }
    Ok(out)
}

/// Upper bound on counting calls before Ting has been asked anything (ruling 70).
pub(crate) fn most_calls(zones: &[cjin_cases::ZoneConfig], files: &[String], tests: &BTreeSet<String>, missing: &BTreeSet<String>,
    others: &[String]) -> usize {
    let widest = zones.iter().map(|z| files.iter().filter(|f| !tests.contains(*f) && z.paths.iter().any(|p| cjin_cases::path_within(p, f))).count())
        .max().unwrap_or(0);
    let filters = cjin_ting_cli::named_filters(&super::init_filter::name_filter(&missing.iter().collect(), others)).len();
    CLASSES * CodePlan::new(widest).len * filters
}

/// The files `filters` match that use a file of `files` directly, as Ting says: one call per filter, each counted.
fn users(ting: &CliTing, files: &[String], filters: &[String], progress: &Progress) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    progress.allow(filters.len())?;
    let (reach, calls) = ting.dependents_named(files, filters).map_err(|e| format!("3:{e}"))?;
    progress.asked(calls);
    let stops = reach.stops();
    if !stops.is_empty() {
        return Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync, then cjin init again.", stops.join("; ")));
    }
    Ok(reach.tests.into_keys().collect())
}
