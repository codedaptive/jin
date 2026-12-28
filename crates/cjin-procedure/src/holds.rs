use crate::caller_env_moved::caller_env_moved;
use crate::World;
use cjin_discovery::MissingStore;
use cjin_store::Receipt;

pub(crate) fn broken(world: &World, missing: &MissingStore, receipt: &Receipt) -> Result<Option<String>, String> {
    if let Some((path, _)) = receipt.outside.iter().find(|(p, h)| crate::outside_moved::outside_moved(world.rows, p, h)) {
        return Ok(Some(format!("{path} changed")));
    }
    if let Some(why) = caller_env_moved(world, receipt)? {
        return Ok(Some(why));
    }
    if let Some(why) = crate::config_moved::config_moved(world, receipt)? {
        return Ok(Some(why));
    }
    if let Some(why) = crate::missing_result::missing_result(missing, receipt) {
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
