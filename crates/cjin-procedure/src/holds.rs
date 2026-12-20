use crate::caller_env_moved::caller_env_moved;
use crate::World;
use cjin_rows::{Row, OUT};
use cjin_discovery::MissingStore;
use cjin_store::Receipt;
use std::collections::HashSet;

fn missing_result(missing: &MissingStore, receipt: &Receipt) -> Option<String> {
    let Some(unstored) = unstored(missing, receipt) else {
        return Some("the store cannot be used, so the results it holds cannot be checked".into());
    };
    unstored.first().map(|test| format!("the result it holds for {test} is no longer stored"))
}

pub(crate) fn unstored(missing: &MissingStore, receipt: &Receipt) -> Option<Vec<String>> {
    if receipt.tests.is_empty() {
        return Some(Vec::new());
    }
    let tests: Vec<_> = receipt.tests.iter().map(|held| held.test.clone()).collect();
    let Some(observations) = missing.observations_checked(&tests) else {
        return (!missing.unusable()).then(Vec::new);
    };
    let stored: HashSet<_> = observations.iter().flat_map(|((test, _), records)| {
        records.iter().map(move |record| (test, &record.id))
    }).collect();
    Some(receipt.tests.iter()
        .filter(|held| !held.result.is_empty() && !stored.contains(&(&held.test, &held.result)))
        .map(|held| held.test.clone()).collect())
}

pub(crate) fn broken(world: &World, missing: &MissingStore, receipt: &Receipt) -> Result<Option<String>, String> {
    if let Some((path, _)) = receipt.outside.iter().find(|(p, h)| world.rows.current(&Row::new(OUT, p.as_str(), h.as_str())) != **h) {
        return Ok(Some(format!("{path} changed")));
    }
    if let Some(why) = caller_env_moved(world, receipt)? {
        return Ok(Some(why));
    }
    if let Some(why) = missing_result(missing, receipt) {
        return Ok(Some(why));
    }
    for child in &receipt.children {
        let below = world.store.receipt(child).map_err(|e| format!("4:{e}"))?;
        let Some(below) = below else {
            return Ok(Some(format!("the receipt below it, {}, no longer holds", &child[..child.len().min(12)])));
        };
        if let Some(why) = broken(world, missing, &below)? {
            return Ok(Some(format!("{} {}: {why}", below.node, below.level)));
        }
    }
    Ok(None)
}

#[cfg(test)]
#[path = "holds_tests.rs"]
mod tests;
