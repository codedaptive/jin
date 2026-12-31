use crate::config_moved::config_moved;
use crate::World;
use cjin_store::Receipt;

pub(crate) const SETTINGS_MOVED: &str = "jin.toml's listing settings changed since its receipt";

pub(crate) fn settings_moved(world: &World, id: &str, level: &str, receipt: Option<&Receipt>) -> Result<bool, String> {
    let latest;
    let receipt = match receipt {
        Some(receipt) => receipt,
        None => match world.store.latest_receipt(id, level).map_err(|e| format!("4:{e}"))? {
            Some(found) => {
                latest = found;
                &latest
            }
            None => return Ok(false),
        },
    };
    Ok(config_moved(world, receipt)?.is_some())
}
