use crate::store_call::StoreCall;
use crate::store_not_ready::store_not_ready;
use crate::unusable_reason::unusable_reason;
use ccsrv_db::OpenMode;
use cjin_cases::{ToolFault, STORE_NOT_READY, STORE_NOT_READY_NOTHING_RUN};
use cjin_store::{OpenError, Store};
use store_memory::Memory;

pub(crate) fn run_with<D: Store + Sync, T>(
    opened: Result<D, OpenError>,
    mode: OpenMode,
    call: &StoreCall,
    body: &mut dyn FnMut(&(dyn Store + Sync)) -> Result<T, String>,
) -> Result<T, String> {
    let result = match opened {
        Ok(db) => body(&db),
        Err(OpenError::Missing(_)) if mode == OpenMode::ReadOnly => body(&Memory::default().with_deadline(call.deadline())),
        Err(error) => return Err(store_not_ready(&format!("{}{}", STORE_NOT_READY_NOTHING_RUN, unusable_reason(&error.to_string())))),
    };
    match result {
        Err(e) if ToolFault::from_text(&e).is_some_and(|fault| fault.reason == STORE_NOT_READY) => Err(e),
        Err(e) if call.heard(&e) => Err(call.refusal().unwrap_or_else(|| {
            store_not_ready(&format!("{}{}", STORE_NOT_READY_NOTHING_RUN, unusable_reason(&e)))
        })),
        other => call.refusal().map_or(other, Err),
    }
}

#[cfg(test)]
#[path = "run_with_tests.rs"]
mod tests;
