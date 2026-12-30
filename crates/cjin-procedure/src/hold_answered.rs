use crate::World;
use cjin_discovery::MissingStore;
use cjin_runner::RunFault;

pub(crate) fn hold_answered(
    world: &World, missing: &MissingStore, results: &[String], receipts: &[String],
) -> Result<(), RunFault> {
    world.store.hold_answered(results, receipts, &[]).map_err(|e| crate::store_write_fault::store_write_fault(&e))?;
    crate::store_ready::store_ready(missing)?;
    Ok(())
}
