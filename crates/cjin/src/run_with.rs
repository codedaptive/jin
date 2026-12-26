use crate::running_build::running_build;
use crate::store_call::StoreCall;
use crate::store_not_ready_nothing_run::store_not_ready_nothing_run;
use ccsrv_db::OpenMode;
use cjin_cases::{ToolFault, STORE_NOT_READY};
use cjin_runner::RunFault;
use cjin_store::{OpenError, Store};
use store_memory::Memory;

pub(crate) fn run_with<D: Store + Sync, T>(
    opened: Result<D, OpenError>,
    mode: OpenMode,
    call: &StoreCall,
    body: &mut dyn FnMut(&(dyn Store + Sync)) -> Result<T, RunFault>,
) -> Result<T, RunFault> {
    let result = match opened {
        Ok(db) => body(&db),
        Err(OpenError::Missing(_)) if mode == OpenMode::ReadOnly => {
            body(&Memory::default().with_deadline(call.deadline()).with_build(running_build()))
        }
        Err(error) => return Err(store_not_ready_nothing_run(&error.to_string()).into()),
    };
    match result {
        Err(e) if ToolFault::from_text(e.message()).is_some_and(|fault| fault.reason == STORE_NOT_READY) => Err(e),
        Err(e) if call.heard(e.message()) => {
            Err(call.refusal().unwrap_or_else(|| store_not_ready_nothing_run(e.message())).into())
        }
        other => {
            let Some(fault) = call.refusal() else { return other };
            match other.as_ref().err().and_then(|e| e.message().strip_prefix("1:")) {
                Some(stop) => Err(format!("1:{}\n{stop}", fault.strip_prefix("4:").unwrap_or(&fault)).into()),
                None => Err(fault.into()),
            }
        }
    }
}

#[cfg(test)]
#[path = "run_with_tests.rs"]
mod tests;
