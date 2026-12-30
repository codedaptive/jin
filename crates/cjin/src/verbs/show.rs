use crate::context::{open_context, Context};
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_procedure::ListingWhy;
use cjin_repo::{FileStates, Repository};
use cjin_repo_git::Git;
use cjin_rows::RowSource;
use cjin_runner::RunFault;
use cjin_store::Store;
use std::cell::{Cell, OnceCell};

pub(crate) fn show(args: &[String]) -> i32 {
    let shown = super::show_result::show_result(args).map_err(RunFault::Failed).and_then(|result| show_in(open_context(false)?, result));
    match shown {
        Ok(text) => crate::answer::answer(&text, 0),
        Err(e) => super::command_error(&e),
    }
}

fn show_in(ctx: Context, result: Option<&str>) -> Result<String, RunFault> {
    let call = StoreCall::new();
    with_store(&ctx, OpenMode::ReadOnly, &call, &mut |db, _| {
        let states = OnceCell::new();
        let met = Cell::new(None);
        let why = |source: &str| {
            listing_why(&ctx, db, &states, source).map_err(|fault| {
                let text = fault.message().to_owned();
                met.set(Some(fault));
                text
            })
        };
        super::shown::shown(db, result, &ctx.config.runners, &why)
            .map_err(|text| met.take().unwrap_or(RunFault::Failed(text)))
    })
}

fn listing_why(
    ctx: &Context, db: &dyn Store, states: &OnceCell<FileStates>, source: &str,
) -> Result<Option<ListingWhy>, RunFault> {
    let evaluator = ctx.evaluator.set_up()?;
    let states = match states.get() {
        Some(read) => read,
        None => {
            let read = Git.file_states(&ctx.repo.top).map_err(cjin_procedure::git_fault)?;
            states.get_or_init(|| read)
        }
    };
    Ok(cjin_procedure::newest_listing_why(db, &Git, &ctx.repo.top, states, &ctx.config.runners, source, &|row| evaluator.current(row))?)
}

#[cfg(test)]
#[path = "show_tests.rs"]
mod tests;
