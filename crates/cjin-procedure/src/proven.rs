//! Step 1 of the procedure alone (ruling 11).
use crate::World;
use cjin_nodes::{Tree, ROOT};
use cjin_report::Report;
use cjin_rows::{Row, ABSENT, OUT};

/// Whether every zone (or the zone `zone`) holds at `level` and every level below it, and, when `level` is above the
/// zones and no zone is named, the repository node: each node and level answered from a receipt that matches its
/// code and its declared outside files, and nothing else. Nothing runs and nothing is written. Each receipt that
/// holds is said; each node and level with none is a finding; the exit is 0 when all hold, else 1. Err `3:` for an
/// unlisted level or zone.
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
            let holds = receipt.filter(|r| r.outside.iter().all(|(p, h)| world.rows.current(&Row::new(OUT, p.as_str(), h.as_str())) == *h));
            match holds {
                Some(receipt) => report.receipts.push(format!("{id} {word}: receipt {} holds.", &receipt.id()[..12])),
                None => {
                    missing += 1;
                    report.findings.push(format!("not proven: {id} {word} has no receipt for its code. prove --level {word} proves it."));
                }
            }
        }
    }
    report.exit = i32::from(missing > 0);
    Ok(())
}
