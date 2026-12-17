//! Which zones to merge, which tests to move or stand apart, and why (ruling 62).
use crate::{Reach, Survey};
use std::collections::BTreeMap;

/// The pairs of zones to merge, each with why, in the order of their worst reach; the zones those merges make
/// together (named after the member the others reach into most), each with its members; the reaches in which test
/// files of one zone use another's code, each with its two fixes; and the pairs to leave alone, worst first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Advice {
    pub merges: Vec<(String, String, Vec<String>)>,
    pub groups: Vec<(String, Vec<String>)>,
    pub tests: Vec<(Reach, String)>,
    pub alone: Vec<Reach>,
}

/// The advice for `reaches` (worst first) in `survey`. A pair is merged only when each zone's code that is not a test
/// uses the other's: they cannot be tested apart. Each merge says the size of the zone it makes, with a warning in the
/// same line when that zone would hold more than a third of the repository's files. Use in one direction is
/// ordinary layering and is left alone; where test files of one zone use another's code, those files are named with
/// the two fixes: declare them at a level above the zones, or test through a stand-in. A test file that already
/// declares a level above the zones is not named.
pub fn advice(survey: &Survey, reaches: &[Reach]) -> Advice {
    let key = |a: &str, b: &str| if a < b { (a.to_string(), b.to_string()) } else { (b.to_string(), a.to_string()) };
    let product = |r: &Reach| {
        let uncertain = survey.uncertain.get(&r.into);
        r.files.iter().filter(|f| !r.tests.contains(f) && !uncertain.is_some_and(|files| files.contains(*f))).count()
    };
    let sizes = sizes(survey);
    let total = survey.files.len();
    let above = survey.above.first().cloned().unwrap_or_else(|| "a level above the zones".to_string());
    let mut why: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut order: Vec<(String, String)> = Vec::new();
    let mut tests = Vec::new();
    for reach in reaches {
        let named: Vec<String> = reach.tests.iter().filter(|t| !survey.above_tests.contains(*t)).cloned().collect();
        if !named.is_empty() {
            let reach = &Reach { tests: named, ..reach.clone() };
            let line = format!(
                "{} test file{} of {} use{} {}'s code directly ({}). A zone's own tests stay inside it: declare {} at a level \
                 above the zones (codechi:test {above}), or test {}'s code through a stand-in in {}.",
                reach.tests.len(), plural(reach.tests.len()), reach.from, if reach.tests.len() == 1 { "s" } else { "" },
                reach.into, names(&reach.tests, 3), if reach.tests.len() == 1 { "it" } else { "them" }, reach.into, reach.from
            );
            tests.push((reach.clone(), line));
        }
        let back = reaches.iter().find(|r| r.from == reach.into && r.into == reach.from);
        let Some(back) = back.filter(|back| product(reach) > 0 && product(back) > 0) else { continue };
        let pair = key(&reach.from, &reach.into);
        if why.contains_key(&pair) {
            continue;
        }
        let size = sizes.get(&pair.0).copied().unwrap_or(0) + sizes.get(&pair.1).copied().unwrap_or(0);
        let (ab, ba) = if reach.from == pair.0 { (product(reach), product(back)) } else { (product(back), product(reach)) };
        why.insert(pair.clone(), vec![format!(
            "{a}'s code uses {b}'s ({ab} file{}) and {b}'s code uses {a}'s ({ba} file{}), not counting tests or uses Ting bound by name only: they cannot be tested \
             apart. Merged they make one zone of {size} files{}",
            plural(ab), plural(ba), warning(size, total), a = pair.0, b = pair.1
        )]);
        order.push(pair);
    }
    let merges: Vec<(String, String, Vec<String>)> = order.iter().map(|p| (p.0.clone(), p.1.clone(), why[p].clone())).collect();
    let alone = reaches.iter().filter(|r| !why.contains_key(&key(&r.from, &r.into)) && r.tests.len() < r.files.len()).cloned().collect();
    Advice { groups: groups(&merges, reaches), merges, tests, alone }
}

/// How many files of the repository each zone holds.
pub(crate) fn sizes(survey: &Survey) -> BTreeMap<String, usize> {
    let mut sizes = BTreeMap::new();
    for file in &survey.files {
        if let Some(zone) = crate::reach::zone_of(survey, file) {
            *sizes.entry(zone).or_insert(0) += 1;
        }
    }
    sizes
}

/// The end of a line saying the size of a zone of `size` files: a warning when that is more than a third of the
/// repository's `total` files, else a full stop.
pub(crate) fn warning(size: usize, total: usize) -> String {
    if size * 3 > total {
        format!(". Warning: that is more than a third of the repository's {total} files, a zone too large to prove a change \
            of it cheaply; look first for the code that makes the two use each other and move it to one of them.")
    } else {
        format!(" of the repository's {total}.")
    }
}

/// The zones the merges make together, each named after the member its fellow members reach into most.
fn groups(merges: &[(String, String, Vec<String>)], reaches: &[Reach]) -> Vec<(String, Vec<String>)> {
    let mut parent: BTreeMap<String, String> = BTreeMap::new();
    fn find(parent: &mut BTreeMap<String, String>, zone: &str) -> String {
        let up = parent.get(zone).cloned().unwrap_or_else(|| zone.to_string());
        if up == zone {
            return up;
        }
        let top = find(parent, &up);
        parent.insert(zone.to_string(), top.clone());
        top
    }
    for (a, b, _) in merges {
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        if ra != rb {
            let (low, high) = if ra < rb { (ra, rb) } else { (rb, ra) };
            parent.insert(high, low);
        }
    }
    let mut members: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let zones: Vec<String> = merges.iter().flat_map(|(a, b, _)| [a.clone(), b.clone()]).collect();
    for zone in zones {
        let root = find(&mut parent, &zone);
        let group = members.entry(root).or_default();
        if !group.contains(&zone) {
            group.push(zone);
        }
    }
    let mut out: Vec<(String, Vec<String>)> = members.into_values().map(|mut group| {
        group.sort();
        let into = |zone: &String| reaches.iter().filter(|r| &r.into == zone && group.contains(&r.from)).map(|r| r.files.len()).sum::<usize>();
        let name = group.iter().max_by(|a, b| into(a).cmp(&into(b)).then(b.cmp(a))).cloned().unwrap_or_default();
        (name, group)
    }).collect();
    out.sort();
    out
}

/// The first `shown` of `files`, and how many more.
pub(crate) fn names(files: &[String], shown: usize) -> String {
    let mut text = files.iter().take(shown).cloned().collect::<Vec<_>>().join(", ");
    if files.len() > shown {
        text.push_str(&format!(" and {} more", files.len() - shown));
    }
    text
}

pub(crate) fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}
