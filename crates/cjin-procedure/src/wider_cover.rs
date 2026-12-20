use crate::scope::Scope;
use crate::write::owner_file;
use crate::World;
use cjin_nodes::ROOT;
use cjin_ting::Passage;
use std::collections::BTreeSet;

type Cover = (BTreeSet<String>, Vec<String>, Vec<String>);

pub(crate) fn wider_cover(
    world: &World,
    scope: &Scope,
    id: &str,
    level: &str,
    test: &str,
    file: &str,
) -> Result<Cover, String> {
    let mut zones = BTreeSet::new();
    let mut files = Vec::new();
    let mut said = Vec::new();
    if id != ROOT || scope.wide.is_some() || !scope.repo_levels.iter().any(|l| l == level) {
        return Ok((zones, files, said));
    }
    if world.store.latest_receipt(ROOT, level).map_err(|e| format!("4:{e}"))?
        .is_some_and(|r| r.tests.iter().any(|t| {
            t.test == test && !t.result.is_empty() && matches!(t.outcome.as_str(), "pass" | "fail" | "error")
        }))
    {
        return Ok((zones, files, said));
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
            Passage::Around => {
                zones.insert(zone.id.clone());
            }
            Passage::CannotSay => {
                zones.insert(zone.id.clone());
                said.push(format!("Ting cannot yet say whether {key} reaches {} through its interface.", zone.id));
            }
        }
    }
    Ok((zones, files, said))
}
