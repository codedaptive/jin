use crate::{mark, Launch};
use cjin_cases::TestCase;
use cjin_store::Store;
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};

pub(super) fn forget_first(
    launch: &Launch, db: &dyn Store, unit: &[&TestCase], forgotten: &Mutex<BTreeSet<String>>, unusable: &OnceLock<String>,
) -> bool {
    if !launch.replacing { return true; }
    let Ok(mut forgotten) = forgotten.lock() else { return false };
    let tests: Vec<(String, Vec<String>)> = unit.iter()
        .filter(|case| !forgotten.contains(&case.id))
        .filter_map(|case| Some((case.id.clone(), launch.holding.get(&case.id).filter(|keys| !keys.is_empty())?.clone())))
        .collect();
    if tests.is_empty() { return true; }
    if unusable.get().is_some() { return false; }
    match db.forget_passes(&tests) {
        Ok(_) => {
            forgotten.extend(tests.into_iter().map(|(test, _)| test));
            true
        }
        Err(error) => {
            mark(unusable, "forget_passes", error);
            false
        }
    }
}
