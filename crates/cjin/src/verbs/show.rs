use crate::tool_fault::tool_fault;
use crate::context::open_context;
use crate::store_call::StoreCall;
use crate::on_unusable::OnUnusable;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;

pub(crate) fn show(args: &[String]) -> i32 {
    if let Some(other) = args.first() {
        return super::command_error(&tool_fault("usage", "cjin show --help", &format!("show does not take {other}.")));
    }
    let shown = (|| -> Result<Vec<String>, String> {
        let ctx = open_context(false)?;
        let call = StoreCall::new();
        with_store(&ctx, OpenMode::ReadOnly, &call, OnUnusable::Empty, &mut |db| {
            Ok(db.findings()?.into_iter().filter_map(|(kind, message)| {
                if kind != "listing" {
                    return Some(format!("{kind}: {message}"));
                }
                let mut parts = message.splitn(3, '\t');
                let (root, _, why) = (parts.next()?, parts.next()?, parts.next()?);
                (!why.is_empty()).then(|| format!("listing: the tests of {root} could not be listed: {why}"))
            }).collect())
        })
    })();
    match shown {
        Ok(lines) => {
            let text: String = lines.into_iter().map(|line| line + "\n").collect();
            crate::answer::answer(&text, 0)
        }
        Err(e) => super::command_error(&e),
    }
}
