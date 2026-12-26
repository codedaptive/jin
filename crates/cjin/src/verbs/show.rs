use crate::context::{open_context, Context};
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_runner::RunFault;

pub(crate) fn show(args: &[String]) -> i32 {
    let shown = super::show_result::show_result(args).map_err(RunFault::Failed).and_then(|result| show_in(open_context(false)?, result));
    match shown {
        Ok(text) => crate::answer::answer(&text, 0),
        Err(e) => super::command_error(&e),
    }
}

fn show_in(ctx: Context, result: Option<&str>) -> Result<String, RunFault> {
    let call = StoreCall::new();
    with_store(&ctx, OpenMode::ReadOnly, &call, &mut |db| super::shown::shown(db, result).map_err(RunFault::Failed))
}

#[cfg(test)]
#[path = "show_tests.rs"]
mod tests;
