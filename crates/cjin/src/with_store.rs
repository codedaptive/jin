use crate::context::Context;
use crate::on_unusable::OnUnusable;
use crate::store_call::StoreCall;
use crate::unusable_store::UnusableStore;
use ccsrv_db::OpenMode;
use cjin_store::{OpenError, Store, Unusable};
use cjin_store_db::{open_store, store_path};
use store_memory::Memory;

pub(crate) fn with_store<T>(
    ctx: &Context,
    mode: OpenMode,
    call: &StoreCall,
    on: OnUnusable,
    body: &mut dyn FnMut(&(dyn Store + Sync)) -> Result<T, String>,
) -> Result<T, String> {
    let path = store_path(&ctx.state_folder, &ctx.repo.id);
    let opened = if mode == OpenMode::ReadOnly && matches!(path.try_exists(), Ok(false)) {
        Err(OpenError::Missing(path))
    } else {
        open_store(&ctx.state_folder, &ctx.repo.id, mode).map(|db| db.with_deadline(call.deadline()))
    };
    run_with(opened, call, on, body)
}

pub(crate) fn run_with<D: Store + Sync, T>(
    opened: Result<D, OpenError>,
    call: &StoreCall,
    on: OnUnusable,
    body: &mut dyn FnMut(&(dyn Store + Sync)) -> Result<T, String>,
) -> Result<T, String> {
    let result = match opened {
        Ok(db) => body(&db),
        Err(error) => {
            if matches!(error, OpenError::Missing(_)) {
                call.no_store();
            } else {
                let said = error.to_string();
                call.missing(&said);
                if on == OnUnusable::Refuse {
                    return body(&UnusableStore(Unusable::of(&said).map_or(said, |unusable| unusable.reason)));
                }
            }
            body(&Memory::default().with_deadline(call.deadline()))
        }
    };
    result.or_else(|e| {
        let Some(unusable) = Unusable::of(&e) else { return Err(e) };
        call.missing(&e);
        match on {
            OnUnusable::Empty => body(&Memory::default()),
            OnUnusable::Refuse => body(&UnusableStore(unusable.reason)),
        }
    })
}

#[cfg(test)]
#[path = "with_store_tests.rs"]
mod tests;
