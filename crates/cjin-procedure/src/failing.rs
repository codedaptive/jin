//! Ruling 43 before anything is trusted or selected: a stored failure, error or dispute for the code now.
use crate::scope::{Changed, Scope};
use crate::stored::stored;
use crate::write::file_of;
use crate::World;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

/// The tests holding a stored result that is not a pass that may belong to a node in `scope`, told from their ids
/// alone before anything is listed. The store is asked only for the ids that start as a test of the scope's nodes can
/// (`prefixes`), so no other test's result is read; what it gives is then held to the scope exactly.
pub(crate) fn unsettled(world: &World, scope: &Scope) -> Result<BTreeSet<String>, String> {
    let found = world.store.unsettled_among(&prefixes(world, scope)).map_err(|e| format!("4:{e}"))?;
    Ok(found.into_iter().filter(|test| {
        world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)).is_some_and(|case| scope.may_hold(&case))
    }).collect())
}

/// How the id of a test a node in `scope` may hold starts: any test of a runner, with the repository node in scope;
/// else, for each path of each zone in scope, a test of a file or package inside it, and for a cargo runner a test of
/// a package whose folder holds the path (`<package>/<kind>/`).
pub(crate) fn prefixes(world: &World, scope: &Scope) -> Vec<String> {
    let mut out = std::collections::BTreeSet::new();
    for runner in &world.config.runners {
        if scope.root {
            out.insert(format!("{}:", runner.name));
            continue;
        }
        for zone in &scope.zones {
            for path in &scope.node(zone).paths {
                out.insert(format!("{}:{path}/", runner.name));
                out.insert(format!("{}:{path}::", runner.name));
                if runner.kind == "cargo" {
                    let mut folder = Some(path.as_str());
                    while let Some(at) = folder {
                        for kind in ["unit", "test", "doc"] {
                            out.insert(format!("{}:{at}/{kind}/", runner.name));
                        }
                        folder = at.rsplit_once('/').map(|(up, _)| up);
                    }
                }
            }
        }
    }
    out.into_iter().collect()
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
