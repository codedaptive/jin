use crate::scope::Scope;
use crate::stored_or_folder::stored_or_folder;
use crate::write::owner_file;
use crate::World;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn local_owner(world: &World, scope: &Scope, id: &str, level: &str, tests: BTreeSet<&str>)
    -> Result<BTreeMap<String, String>, String> {
    let mut owners = BTreeMap::new();
    for test in tests {
        let case = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner));
        if !case.is_some_and(|case| scope.near(id, &case)) {
            continue;
        }
        let Some(file) = owner_file(world, test)? else { continue };
        owners.insert(test.to_owned(), file);
    }
    let mut owners = stored_or_folder(world.store, owners)?;
    owners.retain(|_, file| scope.owns(id, level, file) || scope.owns_product(id, level, file)
        || scope.runs_undeclared(id, level, file));
    Ok(owners)
}
