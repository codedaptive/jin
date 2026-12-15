//! Step 1 of the procedure alone (ruling 11).
use crate::holds::broken;
use crate::World;
use cjin_nodes::{Tree, ROOT};
use cjin_report::Report;
use cjin_rows::ABSENT;

/// Whether every zone (or the zone `zone`) holds at `level` and every level below it, and, when `level` is above the
/// zones and no zone is named, the repository node: each node and level answered from a receipt that matches its
/// code, whose declared outside files are unchanged and whose receipts below it still hold (ruling 34), and nothing
/// else. Each receipt that holds is said with what it stands for (every test, or the tests it holds); each node and
/// level with none is a finding. Nothing runs, nothing is written and nothing is created. The exit is 0 when all
/// hold, else 1. Err `3:` for an unlisted level or zone.
pub fn proven(world: &World, level: &str, zone: Option<&str>, report: &mut Report) -> Result<(), String> {
    let levels = &world.config.levels;
    let at = levels.iter().position(|word| word == level)
        .ok_or_else(|| format!("3:{level} is not one of the levels in jin.toml (levels: {}).", levels.join(", ")))?;
    let states = world.repo.file_states(world.top).map_err(|e| format!("4:{e}"))?;
    let files: Vec<String> = states.0.iter().filter(|(_, s)| s.as_str() != ABSENT).map(|(p, _)| p.clone()).collect();
    let tree = Tree::build(levels, &world.config.zones, &files);
    let top = tree.root().tier;
    let mut nodes: Vec<(String, Vec<String>)> = match zone {
        Some(name) if tree.node(&format!("zone:{name}")).is_none() => {
            return Err(format!("3:jin.toml declares no zone {name}."));
        }
        Some(name) => vec![(format!("zone:{name}"), tree.node(&format!("zone:{name}")).map(|n| n.paths.clone()).unwrap_or_default())],
        None => tree.children(ROOT).iter().map(|n| (n.id.clone(), n.paths.clone())).collect(),
    };
    let zone_levels: Vec<&String> = levels[..=at].iter().filter(|l| tree.tier_of(l).is_some_and(|t| t < top)).collect();
    let repo_levels: Vec<&String> = levels[..=at].iter().filter(|l| zone.is_none() && tree.tier_of(l) == Some(top)).collect();
    if !repo_levels.is_empty() {
        nodes.push((ROOT.to_string(), vec![String::new()]));
    }
    let mut missing = 0;
    for (id, paths) in &nodes {
        let code = states.code_hash(paths);
        let asked = if id == ROOT { &repo_levels } else { &zone_levels };
        for word in asked.iter() {
            let receipt = world.store.receipt_for(id, word, &code).map_err(|e| format!("4:{e}"))?;
            let why = match &receipt {
                Some(receipt) => broken(world, receipt)?.map(|why| format!(": its receipt no longer holds ({why})")),
                None => Some(" has no receipt for its code".to_string()),
            };
            match (receipt, why) {
                (Some(receipt), None) => {
                    let stands = if receipt.complete { "every test" } else { "the tests it holds" };
                    report.receipts.push(format!("{id} {word}: receipt {} holds ({stands}, {} tests).", &receipt.id()[..12], receipt.tests.len()));
                }
                (_, why) => {
                    missing += 1;
                    let why = why.unwrap_or_default();
                    report.findings.push(format!("not proven: {id} {word}{why}. prove --level {word} proves it."));
                }
            }
        }
    }
    report.exit = i32::from(missing > 0);
    Ok(())
}
