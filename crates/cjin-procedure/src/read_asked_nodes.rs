use crate::asked_nodes::AskedNodes;
use crate::World;
use cjin_cases::ToolFault;
use cjin_nodes::{Tree, ROOT};
use cjin_rows::ABSENT;
use cjin_runner::RunFault;

pub(crate) fn read_asked_nodes(world: &World, level: &str, zone: Option<&str>) -> Result<AskedNodes, RunFault> {
    let levels = &world.config.levels;
    let at = levels.iter().position(|word| word == level).ok_or_else(|| {
        let (listed, path) = if levels.is_empty() {
            ("none".into(), "the levels line added to jin.toml: levels = [\"zut\", \"zit\", \"rit\"]".into())
        } else {
            (levels.join(", "), format!("cjin prove --level <{}>", levels.join("|")))
        };
        ToolFault::new("usage", path).error(&format!("{level} is not one of the levels in jin.toml (levels: {listed})."))
    })?;
    let states = world.repo.file_states(world.top).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
    let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != ABSENT).map(|(p, _)| p.clone()).collect();
    let tree = Tree::build(levels, &world.config.zones, &files);
    let top = tree.root().tier;
    let asked = &levels[..=at];
    let zone_levels: Vec<String> = asked.iter().filter(|l| tree.tier_of(l).is_some_and(|t| t < top)).cloned().collect();
    let repo_levels: Vec<String> = match zone {
        Some(_) => Vec::new(),
        None => asked.iter().filter(|l| tree.tier_of(l) == Some(top)).cloned().collect(),
    };
    let candidates: Vec<String> = match zone {
        Some(name) => {
            let id = format!("zone:{name}");
            if tree.node(&id).is_none() {
                let names: Vec<&str> = world.config.zones.iter().map(|z| z.name.as_str()).collect();
                let path = if names.is_empty() { "without --zone".into() } else {
                    format!("cjin prove --level {level} --zone <{}>", names.join("|"))
                };
                return Err(RunFault::Failed(ToolFault::new("usage", path).error(&format!("jin.toml declares no zone {name} (zones: {}).", names.join(", ")))));
            }
            vec![id]
        }
        None => tree.children(ROOT).iter().map(|zone| zone.id.clone()).collect(),
    };
    Ok(AskedNodes { states, files, tree, zone_levels, repo_levels, candidates })
}
