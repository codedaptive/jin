use crate::context::Context;
use crate::running_build::running_build;
use crate::store_call::StoreCall;
use ccsrv_db::OpenMode;
use cjin_store::OpenError;
use cjin_store_db::{open_store, Database};

pub(crate) fn store_opened(ctx: &Context, mode: OpenMode, call: &StoreCall) -> Result<Database, OpenError> {
    let (Some(name), Some(id)) = (ctx.name.as_deref(), ctx.repo.id.as_deref()) else {
        return Err(OpenError::Missing(ctx.state_folder.clone()));
    };
    let opened = open_store(&ctx.state_folder, name, id, mode);
    call.opened(&opened);
    opened.map(|db| {
        db.with_deadline(call.deadline())
            .with_build(running_build())
            .with_kinds(cjin_cases::runner_kinds(&ctx.config.runners))
    })
}

#[cfg(test)]
#[path = "store_opened_tests.rs"]
mod tests;
