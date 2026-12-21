use crate::Ask;
use cjin_cases::ToolFault;
use cjin_discovery::MissingStore;

pub(crate) fn store_ready(missing: &MissingStore, ask: &Ask) -> Result<(), String> {
    if ask.full && !ask.because.is_empty() {
        return Ok(());
    }
    match missing.unusable_reason() {
        Some(reason) => Err(ToolFault::new("store-not-ready", "the same command once ready")
            .error(&format!("store not ready, nothing run: {reason}"))),
        None => Ok(()),
    }
}
