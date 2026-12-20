use crate::scope::Scope;
use crate::write::owner_file;
use crate::World;
use cjin_nodes::ROOT;
use cjin_ting::Passage;
use std::collections::BTreeSet;

pub(crate) fn wider_cover(
    world: &World,
    scope: &Scope,
    id: &str,
    level: &str,
    test: &str,
    file: &str,
) -> Result<(BTreeSet<String>, Vec<String>), String> {
    let mut zones = BTreeSet::new();
    let mut files = Vec::new();
    if id != ROOT || scope.wide.is_some() || !scope.repo_levels.iter().any(|l| l == level) {
        return Ok((zones, files));
    }
    if world.store.latest_receipt(ROOT, level).map_err(|e| format!("4:{e}"))?
        .is_some_and(|r| r.tests.iter().any(|t| t.test == test))
    {
        return Ok((zones, files));
    }
    let owner = owner_file(world, test)?;
    for zone in scope.tree.children(ROOT) {
        let reach = scope.zone_reach(world, &zone.id)?;
        let Some(key) = std::iter::once(file).chain(owner.as_deref()).find(|key| reach.contains_key(*key)) else {
            continue;
        };
        let node = scope.node(&zone.id);
        match world.ting.passage(key, &node.paths).map_err(crate::ting_error::ting_error)? {
            Passage::Through => files.extend(scope.reaching(world, &node.files, key)?),
            Passage::Around | Passage::CannotSay => {
                zones.insert(zone.id.clone());
            }
        }
    }
    Ok((zones, files))
}
