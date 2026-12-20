use crate::{mark, Launch};
use cjin_cases::TestCase;
use cjin_store::{Observation, Store};
use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, OnceLock};

#[cfg(test)]
#[path = "forget_first_tests.rs"]
mod tests;

type Found = HashMap<(String, String), Vec<Observation>>;

pub(super) fn forget_first(
    launch: &Launch, db: &dyn Store, unit: &[&TestCase], forgotten: &Mutex<BTreeSet<String>>, unusable: &OnceLock<String>,
) -> bool {
    if !launch.replacing { return true; }
    let mut forgotten = forgotten.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let named: Vec<(String, Vec<String>)> = unit.iter()
        .filter(|case| !forgotten.contains(&case.id))
        .filter_map(|case| Some((case.id.clone(), launch.holding.get(&case.id).filter(|keys| !keys.is_empty())?.clone())))
        .collect();
    if named.is_empty() { return true; }
    if unusable.get().is_some() { return false; }
    let ids: Vec<String> = named.iter().map(|(test, _)| test.clone()).collect();
    let found = match db.observations_of(&ids) {
        Ok(found) => found,
        Err(error) => {
            mark(unusable, "observations_of", error);
            return false;
        }
    };
    let tests: Vec<_> = named.into_iter().filter_map(|(test, keys)| {
        let keys = forgettable(launch, &found, &test, &keys);
        (!keys.is_empty()).then_some((test, keys))
    }).collect();
    if !tests.is_empty() {
        if let Err(error) = db.forget_passes(&tests) {
            mark(unusable, "forget_passes", error);
            return false;
        }
    }
    forgotten.extend(ids);
    true
}

fn forgettable(launch: &Launch, found: &Found, test: &str, keys: &[String]) -> Vec<String> {
    let on = |key: &String| found.get(&(test.to_string(), key.clone())).into_iter().flatten();
    let pre_call_failure = keys.iter().flat_map(on)
        .any(|result| !launch.saved.contains(&result.id) && (result.outcome == "fail" || result.outcome == "error"));
    if pre_call_failure { return Vec::new(); }
    keys.iter().filter(|key| !on(key).any(|result| launch.saved.contains(&result.id))).cloned().collect()
}
