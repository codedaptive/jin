use crate::context::Context;
use crate::run_with::run_with;
use crate::store_call::StoreCall;
use crate::store_opened::store_opened;
use ccsrv_db::OpenMode;
use cjin_store::Store;

pub(crate) fn with_store<T>(
    ctx: &Context,
    mode: OpenMode,
    call: &StoreCall,
    body: &mut dyn FnMut(&(dyn Store + Sync)) -> Result<T, String>,
) -> Result<T, String> {
    run_with(store_opened(ctx, mode, call), mode, call, body)
}
