use crate::World;
use cjin_discovery::MissingStore;

pub(crate) fn lost_result(world: &World, missing: &MissingStore, node: &str, levels: &[String]) -> Result<bool, String> {
    for level in levels {
        let Some(receipt) = world.store.latest_receipt(node, level).map_err(|e| format!("4:{e}"))? else { continue };
        let Some(unstored) = crate::unstored_results::unstored_results(missing, &receipt) else { continue };
        if unstored.iter().any(|(_, gone)| *gone) {
            return Ok(true);
        }
    }
    Ok(false)
}
