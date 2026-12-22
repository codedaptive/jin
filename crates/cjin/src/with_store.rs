use crate::context::Context;
use crate::store_call::StoreCall;
use ccsrv_db::OpenMode;
use cjin_store::{OpenError, Store};
use cjin_store_db::{open_store, store_path};
use store_memory::Memory;

pub(crate) fn with_store<T>(
    ctx: &Context,
    mode: OpenMode,
    call: &StoreCall,
    body: &mut dyn FnMut(&(dyn Store + Sync)) -> Result<T, String>,
) -> Result<T, String> {
    let path = store_path(&ctx.state_folder, &ctx.repo.id);
    let opened = if mode == OpenMode::ReadOnly && matches!(path.try_exists(), Ok(false)) {
        Err(OpenError::Missing(path))
    } else {
        open_store(&ctx.state_folder, &ctx.repo.id, mode).map(|db| db.with_deadline(call.deadline()))
    };
    run_with(opened, call, body)
}

fn run_with<D: Store + Sync, T>(
    opened: Result<D, OpenError>,
    call: &StoreCall,
    body: &mut dyn FnMut(&(dyn Store + Sync)) -> Result<T, String>,
) -> Result<T, String> {
    let result = match opened {
        Ok(db) => body(&db),
        Err(error) => {
            if !matches!(error, OpenError::Missing(_)) {
                call.missing(&error.to_string());
            }
            body(&Memory::default().with_deadline(call.deadline()))
        }
    };
    let result = match result {
        Err(e) if call.heard(&e) => match call.refusal() {
            Some(fault) => Err(fault),
            None => body(&Memory::default()),
        },
        other => other,
    };
    call.refusal().map_or(result, Err)
}

#[cfg(test)]
#[path = "with_store_tests.rs"]
mod tests;
