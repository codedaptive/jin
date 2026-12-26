use crate::running_build::running_build;
use crate::store_call::StoreCall;
use crate::store_not_ready_nothing_run::store_not_ready_nothing_run;
use ccsrv_db::OpenMode;
use cjin_cases::{ToolFault, STORE_NOT_READY};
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
        Err(OpenError::Missing(_)) if mode == OpenMode::ReadOnly => {
            body(&Memory::default().with_deadline(call.deadline()).with_build(running_build()))
        }
        Err(error) => return Err(store_not_ready_nothing_run(&error.to_string())),
    };
    match result {
        Err(e) if ToolFault::from_text(&e).is_some_and(|fault| fault.reason == STORE_NOT_READY) => Err(e),
        Err(e) if call.heard(&e) => Err(call.refusal().unwrap_or_else(|| store_not_ready_nothing_run(&e))),
        other => {
            let Some(fault) = call.refusal() else { return other };
            match other.as_ref().err().and_then(|e| e.strip_prefix("1:")) {
                Some(stop) => Err(format!("1:{}\n{stop}", fault.strip_prefix("4:").unwrap_or(&fault))),
                None => Err(fault),
            }
        }
    }
}

#[cfg(test)]
#[path = "run_with_tests.rs"]
mod tests;
