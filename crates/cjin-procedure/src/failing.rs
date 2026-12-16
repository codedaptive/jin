//! Ruling 43 before anything is trusted or selected: a stored failure, error or dispute for the code now.
use crate::scope::{Changed, Scope};
use crate::stored::stored;
use crate::write::file_of;
use crate::World;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

/// The tests holding a stored result that is not a pass that may belong to a node in `scope`, told from their ids
/// alone before anything is listed: the rest of the store's answer is dropped at once and never looked at again.
pub(crate) fn unsettled(world: &World, scope: &Scope) -> Result<BTreeSet<String>, String> {
    let all = world.store.unsettled().map_err(|e| format!("4:{e}"))?;
    Ok(all.into_iter().filter(|test| {
        world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)).is_some_and(|case| scope.may_hold(&case))
    }).collect())
}

/// How the reason a test was picked for its stored failure, error or dispute starts.
pub(crate) const STORED: &str = "a stored ";

/// The tests of node `id` at `level`, among `unsettled` (the tests holding a stored result that is not a pass), whose
/// stored results answer for the code now with a failure, an error or a dispute, each with that outcome, judged as
/// `stored` judges a picked test. A test a partial receipt left out counts as much as one it holds. An id whose path
/// lies outside the node is passed over before its file is asked for.
pub(crate) fn failing(world: &World, scope: &Scope, id: &str, level: &str, changed: &Changed, unsettled: &BTreeSet<String>)
    -> Result<Vec<(String, String)>, String> {
    let mut picked = Vec::new();
    let mut files = BTreeMap::new();
    for test in unsettled {
        let Some(case) = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) else { continue };
        if !scope.near(id, &case) {
            continue;
        }
        let Some(file) = file_of(world, test)? else { continue };
        if scope.owns(id, level, &file) || scope.owns_product(id, level, &file) {
            files.insert(test.clone(), file);
            picked.push((case, Vec::new()));
        }
    }
    if picked.is_empty() {
        return Ok(Vec::new());
    }
    let judged = stored(world, scope, id, level, changed, picked, &files, false)?;
    Ok(judged.answered.into_iter().filter(|(_, answer)| answer.outcome != "pass").map(|(case, answer)| (case.id, answer.outcome)).collect())
}
