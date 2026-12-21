use crate::current_declared::current_declared;
use crate::scope::Scope;
use crate::{Declared, World};
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn unzoned_changed(
    world: &World, scope: &Scope,
) -> Result<BTreeMap<String, String>, String> {
    if scope.root {
        return Ok(BTreeMap::new());
    }
    let test_files = scope.test_files(world)?;
    let files: BTreeSet<_> = scope.moved.iter()
        .chain(scope.changed.values().flat_map(|changed| &changed.files))
        .collect();
    let states: BTreeMap<String, String> = files.into_iter()
        .filter(|file| test_files.contains(*file) && scope.zone_of(file).is_none())
        .filter(|file| scope.states.file(file) != ABSENT)
        .map(|file| (file.clone(), scope.states.file(file).to_string()))
        .collect();
    let declared = current_declared(world, &states)?;
    let above = world.config.levels.iter().find(|level| scope.tree.tier_of(level) == Some(scope.tree.root().tier));
    Ok(declared.into_iter().filter_map(|(file, declaration)| match declaration {
        Declared::Listed(level) if scope.tree.tier_of(&level).is_some_and(|tier| tier < scope.tree.root().tier) =>
            Some((file.clone(), crate::unzoned_level::unzoned_level(&file, &level, above.map(String::as_str)))),
        _ => None,
    }).collect())
}
