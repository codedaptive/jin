use crate::context::Context;
use crate::run_with::run_with;
use crate::store_call::StoreCall;
use crate::store_opened::store_opened;
use ccsrv_db::OpenMode;
use cjin_runner::RunFault;
use cjin_store::{RunSettlement, Store};

pub(crate) fn with_store<T>(
    ctx: &Context,
    mode: OpenMode,
    call: &StoreCall,
    body: &mut dyn FnMut(&(dyn Store + Sync), &(dyn RunSettlement + Sync)) -> Result<T, RunFault>,
) -> Result<T, RunFault> {
    run_with(store_opened(ctx, mode, call), mode, call, body)
}
