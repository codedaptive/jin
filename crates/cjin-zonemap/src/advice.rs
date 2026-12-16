//! Which zones to consider merging, and why.
use crate::{Reach, Survey};
use std::collections::BTreeMap;

/// The pairs of zones to consider merging, each with why, in the order of their worst reach; the zones those merges
/// make together (named after the member the others reach into most), each with its members; and the pairs to leave
/// alone, worst first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Advice {
    pub merges: Vec<(String, String, Vec<String>)>,
    pub groups: Vec<(String, Vec<String>)>,
    pub alone: Vec<Reach>,
}

/// The advice for `reaches` (worst first) in `survey`. A pair is to be considered for merging when a test file of
/// one zone that declares a zone level uses the other's code directly (a zone's own tests stay inside it), or when
/// each zone uses the other (they change together). Every other pair is left alone: one zone's code using
/// another's is what zones are for.
pub fn advice(survey: &Survey, reaches: &[Reach]) -> Advice {
    let key = |a: &str, b: &str| if a < b { (a.to_string(), b.to_string()) } else { (b.to_string(), a.to_string()) };
    let mut why: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut order: Vec<(String, String)> = Vec::new();
    for reach in reaches {
        let pair = key(&reach.from, &reach.into);
        let mut reasons = Vec::new();
        if !reach.tests.is_empty() {
            let levels: Vec<&str> = reach.tests.iter().filter_map(|t| survey.zone_tests.get(t)).map(String::as_str).collect();
            let mut levels = levels;
            levels.sort_unstable();
            levels.dedup();
            reasons.push(format!(
                "{} test file{} of {}, declared {}, use{} {}'s code directly ({}). A zone's own tests stay inside it: either the two \
                 are one zone, or those tests belong above the zones ({}).",
                reach.tests.len(), plural(reach.tests.len()), reach.from, levels.join(" or "),
                if reach.tests.len() == 1 { "s" } else { "" }, reach.into, names(&reach.tests, 2),
                if survey.above.is_empty() { "a level above the zones".to_string() } else { survey.above.join(", ") }
            ));
        }
        if reaches.iter().any(|r| r.from == reach.into && r.into == reach.from) {
            reasons.push(format!(
                "{} and {} use each other ({} file(s) of {}, {} of {}): they change together, and neither can be proved before the other.",
                pair.0, pair.1, count(reaches, &pair.0, &pair.1), pair.0, count(reaches, &pair.1, &pair.0), pair.1
            ));
        }
        if reasons.is_empty() {
            continue;
        }
        if !why.contains_key(&pair) {
            order.push(pair.clone());
        }
        let entry = why.entry(pair).or_default();
        for reason in reasons {
            if !entry.contains(&reason) {
                entry.push(reason);
            }
        }
    }
    let merges: Vec<(String, String, Vec<String>)> = order.iter().map(|p| (p.0.clone(), p.1.clone(), why[p].clone())).collect();
    let alone = reaches.iter().filter(|r| !why.contains_key(&key(&r.from, &r.into))).cloned().collect();
    Advice { groups: groups(&merges, reaches), merges, alone }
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

fn count(reaches: &[Reach], from: &str, into: &str) -> usize {
    reaches.iter().find(|r| r.from == from && r.into == into).map_or(0, |r| r.files.len())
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
