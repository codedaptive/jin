use crate::scope::Scope;
use crate::stored_owners::stored_owners;
use crate::write::owner_file;
use crate::World;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn local_owner(world: &World, scope: &Scope, id: &str, level: &str, tests: BTreeSet<&str>)
    -> Result<BTreeMap<String, String>, String> {
    let mut owners = BTreeMap::new();
    let mut folders = Vec::new();
    for test in tests {
        let case = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner));
        if !case.is_some_and(|case| scope.near(id, &case)) {
            continue;
        }
        let Some(file) = owner_file(world, test)? else { continue };
        if file.ends_with('/') {
            folders.push(test.to_owned());
        }
        owners.insert(test.to_owned(), file);
    }
    owners.extend(stored_owners(world.store, &folders)?);
    owners.retain(|_, file| scope.owns(id, level, file) || scope.owns_product(id, level, file)
        || scope.runs_undeclared(id, level, file));
    Ok(owners)
}
