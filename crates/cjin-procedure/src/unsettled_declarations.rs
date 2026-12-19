use crate::scope::Scope;
use crate::World;
use cjin_cases::TestCase;
use std::collections::BTreeSet;

pub(crate) fn read_unsettled_declarations(world: &World, scope: &mut Scope) -> Result<(), String> {
    if !scope.root {
        return Ok(());
    }
    let unzoned: Vec<&String> = scope.tree.root().files.iter().filter(|f| scope.zone_of(f).is_none()).collect();
    if unzoned.is_empty() {
        return Ok(());
    }
    let found = crate::unsettled_among::unsettled_among(world, &crate::failing::prefixes_of(world, &unzoned, false))?;
    let mut files = BTreeSet::new();
    for test in &found {
        let Some((runner, case)) = world.config.runners.iter().find_map(|r| Some((r, TestCase::parse(test, r)?))) else { continue };
        let kind = world.runners.runner(&runner.kind);
        let file = kind.file_of(&case)?;
        if file.ends_with('/') {
            files.extend(kind.holder_of(&case));
        }
        files.insert(file);
    }
    scope.read_declarations(world, &files, &BTreeSet::new())
}
