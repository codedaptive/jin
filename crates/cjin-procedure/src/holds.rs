use crate::caller_env_moved::caller_env_moved;
use crate::World;
use cjin_rows::{Row, OUT};
use cjin_store::{Receipt, Unusable};
use std::collections::HashSet;

fn missing_result(world: &World, receipt: &Receipt) -> Result<Option<String>, String> {
    if receipt.tests.is_empty() {
        return Ok(None);
    }
    let tests: Vec<_> = receipt.tests.iter().map(|held| held.test.clone()).collect();
    let observations = match world.store.observations_of(&tests) {
        Ok(records) => records,
        Err(e) if Unusable::of(&e).is_some() => return Err(format!("4:{e}")),
        Err(_) => return Ok(Some("the results it rests on cannot be read".into())),
    };
    let stored: HashSet<_> = observations.iter().flat_map(|((test, _), records)| {
        records.iter().map(move |record| (test, &record.id))
    }).collect();
    Ok(receipt.tests.iter()
        .find(|held| !held.result.is_empty() && !stored.contains(&(&held.test, &held.result)))
        .map(|held| format!("the result it holds for {} is no longer stored", held.test)))
}

pub(crate) fn broken(world: &World, receipt: &Receipt) -> Result<Option<String>, String> {
    if let Some((path, _)) = receipt.outside.iter().find(|(p, h)| world.rows.current(&Row::new(OUT, p.as_str(), h.as_str())) != **h) {
        return Ok(Some(format!("{path} changed")));
    }
    if let Some(why) = caller_env_moved(world, receipt)? {
        return Ok(Some(why));
    }
    if let Some(why) = missing_result(world, receipt)? {
        return Ok(Some(why));
    }
    for child in &receipt.children {
        let below = world.store.receipt(child).map_err(|e| format!("4:{e}"))?;
        let Some(below) = below else {
            return Ok(Some(format!("the receipt below it, {}, no longer holds", &child[..child.len().min(12)])));
        };
        if let Some(why) = broken(world, &below)? {
            return Ok(Some(format!("{} {}: {why}", below.node, below.level)));
        }
    }
    Ok(None)
}
