//! Step 1 of the procedure alone (ruling 11).
use crate::failing::failing;
use crate::holds::broken;
use crate::scope::Scope;
use crate::{Ask, World};
use cjin_nodes::ROOT;
use cjin_report::Report;

/// Whether every zone (or the zone `zone`) holds at `level` and every level below it, and, when `level` is above the
/// zones and no zone is named, the repository node: each node and level answered from a receipt that matches its
/// code, whose declared outside files are unchanged and whose receipts below it still hold (ruling 34), and for which
/// no stored failure, error or dispute of a test of the node there answers for the code now, whether a listing names
/// that test now or not (ruling 43, as `prove` judges it). Each receipt that holds is said with what it stands for
/// (every test, or the tests it holds), and its tests are counted as answered by receipt, as `prove` counts them
/// (ruling 85); each node and level with none is a finding. Nothing runs, nothing is written
/// and nothing is created. The exit is 0 when all hold, else 1; 3, saying why, when a runner root of a node in scope
/// last failed to list its tests for the files it holds now (ruling 78). Err `3:` for an unlisted level or zone, or
/// when Ting cannot answer.
pub fn proven(world: &World, level: &str, zone: Option<&str>, report: &mut Report) -> Result<(), String> {
    let ask = Ask { level: level.to_string(), zone: zone.map(String::from), base: "HEAD".into(), full: true, ..Ask::default() };
    let mut findings = Vec::new();
    let scope = Scope::open(world, &ask, &mut findings)?;
    let unsettled = crate::failing::unsettled(world, &scope)?;
    let mut nodes: Vec<(String, &Vec<String>)> = scope.zones.iter().map(|z| (z.clone(), &scope.zone_levels)).collect();
    if scope.root {
        nodes.push((ROOT.to_string(), &scope.repo_levels));
    }
    let mut missing = 0;
    let mut unlistable = Vec::new();
    for (id, asked) in &nodes {
        let (code, _) = scope.code(id);
        for runner in &world.config.runners {
            for root in runner.roots.iter().filter(|root| scope.overlaps(id, &root.path)) {
                let source = format!("{}:{}", runner.name, root.path);
                if let Some(why) = crate::listing::listing_failed(world.store, &scope.states, &source)? {
                    unlistable.push(format!("{id}: its tests cannot be known: the last listing of {source} failed for the files it \
                        holds now ({why}). Fix what stopped it, then prove."));
                }
            }
        }
        for word in asked.iter() {
            let receipt = world.store.receipt_for(id, word, &code).map_err(|e| format!("4:{e}"))?;
            let mut why = match &receipt {
                Some(receipt) => broken(world, receipt)?.map(|why| format!(": its receipt no longer holds ({why})")),
                None => Some(" has no receipt for its code".to_string()),
            };
            if why.is_none() {
                let changed = scope.changed.get(&(id.clone(), word.clone())).cloned().unwrap_or_default();
                let failed = failing(world, &scope, id, word, &changed, &unsettled)?;
                if let Some((test, outcome)) = failed.first() {
                    let more = if failed.len() > 1 { format!(" and {} more", failed.len() - 1) } else { String::new() };
                    why = Some(format!(": {test}{more} has a stored {outcome} for the code now"));
                }
            }
            match (receipt, why) {
                (Some(receipt), None) => {
                    let stands = if receipt.complete { "every test" } else { "the tests it holds" };
                    report.receipts.push(format!("{id} {word}: receipt {} holds ({stands}, {} tests).", &receipt.id()[..12], receipt.tests.len()));
                    report.held += receipt.tests.len();
                    report.inventory += receipt.tests.len();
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
    if !unlistable.is_empty() {
        unlistable.dedup();
        report.refusal = Some(unlistable.join("\n"));
        report.exit = 3;
    }
    Ok(())
}
