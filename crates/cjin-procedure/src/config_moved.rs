use crate::config_digest_now::config_digest_now;
use crate::World;
use cjin_store::Receipt;

pub(crate) fn config_moved(world: &World, receipt: &Receipt) -> Result<Option<String>, String> {
    let stored = world.store.config_digest_of_receipt(&receipt.id()).map_err(|e| format!("4:{e}"))?;
    Ok((stored != Some(config_digest_now(world))).then(|| "the stored digest is missing or differs".to_string()))
}
