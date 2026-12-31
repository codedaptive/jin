use crate::store_not_ready::store_not_ready;
use crate::Ask;
use cjin_discovery::MissingStore;

pub(crate) fn store_ready(missing: &MissingStore, ask: &Ask) -> Result<(), String> {
    if ask.full && !ask.because.is_empty() {
        return Ok(());
    }
    match missing.unusable_reason() {
        Some(reason) => Err(store_not_ready().error(&format!("store not ready, nothing run: {reason}"))),
        None => Ok(()),
    }
}
