use cjin_store::{Counted, Observation};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct Judged<'a> {
    pub(super) kept: Vec<&'a Observation>,
    pub(super) held: Vec<String>,
    pub(super) missing: Vec<String>,
}

pub(super) fn judged<'a>(
    test: &str,
    observations: &'a HashMap<(String, String), Vec<Observation>>,
    holding: HashSet<String>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Judged<'a>, String> {
    let mut judged = Judged::default();
    for ((t, key), rows) in observations {
        if t != test {
            continue;
        }
        match cjin_store::counted(rows, &output)? {
            Counted::Missing(id) => judged.missing.push(id),
            Counted::Kept(results) if !results.is_empty() && holding.contains(key) => {
                judged.kept.extend(results);
                judged.held.push(key.clone());
            }
            Counted::Kept(_) => {}
        }
    }
    Ok(judged)
}
