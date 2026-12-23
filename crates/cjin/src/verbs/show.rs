use crate::context::open_context;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;

pub(crate) fn show(args: &[String]) -> i32 {
    let shown = (|| {
        let result = super::show_result::show_result(args)?;
        let ctx = open_context(false)?;
        let call = StoreCall::new();
        with_store(&ctx, OpenMode::ReadOnly, &call, &mut |db| super::shown::shown(db, result))
    })();
    match shown {
        Ok(text) => crate::answer::answer(&text, 0),
        Err(e) => super::command_error(&e),
    }
}
