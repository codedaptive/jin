use std::collections::{BTreeMap, BTreeSet};

/// The most classes the zones are asked in: a ceiling on the questions whatever the repository (ruling 70).
const CLASSES: usize = 8;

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

    pub(crate) fn width(class: &[String], sources: &BTreeMap<String, Vec<String>>) -> usize {
        bits(widest(class, sources))
    }

    pub(crate) fn calls(&self, sources: &BTreeMap<String, Vec<String>>) -> usize {
        self.classes.iter().map(|class| 2 * Self::width(class, sources) * self.filters.len()).sum()
    }
}

fn widest(class: &[String], sources: &BTreeMap<String, Vec<String>>) -> usize {
    class.iter().map(|zone| sources.get(zone).map_or(0, Vec::len)).max().unwrap_or(0)
}

fn bits(widest: usize) -> usize {
    if widest == 0 { 0 } else { (usize::BITS - widest.saturating_sub(1).leading_zeros()).max(1) as usize }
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
