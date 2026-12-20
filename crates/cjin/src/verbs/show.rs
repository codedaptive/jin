use crate::context::open_context;
use crate::store_call::{CallKind, StoreCall};
use crate::on_unusable::OnUnusable;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;

pub(crate) fn show(args: &[String]) -> i32 {
    let asked = args.iter().any(|arg| arg == "--json");
    let (result, json) = match super::show_result::show_result(args) {
        Ok(result) => result,
        Err(refused) => return failed(asked, &refused),
    };
    let shown = (|| -> Result<(String, Option<String>), String> {
        let ctx = open_context(false)?;
        let call = StoreCall::new(CallKind::Show);
        with_store(&ctx, OpenMode::ReadOnly, &call, OnUnusable::Empty, &mut |db| super::shown::shown(db, result, json, call.unusable_reason()))
    })();
    match shown {
        Ok((out, None)) => crate::answer::answer(&out, 0),
        Ok((out, Some(fault))) => {
            let exit = super::command_error(&fault, false);
            crate::answer::answer(&out, exit)
        }
        Err(e) => failed(asked, &e),
    }
}

fn failed(json: bool, error: &str) -> i32 {
    let exit = super::command_error(error, false);
    if json {
        crate::answer::answer(&super::show_fault::show_fault(error), exit)
    } else {
        exit
    }
}
