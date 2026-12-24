use super::help::USAGE;
use super::prune_said::prune_said;
use crate::store_call::StoreCall;
use crate::store_opened::store_opened;
use crate::tool_fault::tool_fault;
use crate::with_prune_context::with_prune_context;
use ccsrv_db::OpenMode;
use cjin_report::Report;
use cjin_store::{History, Prune, Unusable};

pub(super) fn prune(args: &[String]) -> i32 {
    let json = match args {
        [] => false,
        [flag] if flag == "--json" => true,
        _ => return super::command_error(&tool_fault(
            "usage", "cjin prune --help", &format!("prune takes only --json.\n{USAGE}"),
        )),
    };
    let call = if json { StoreCall::reporting() } else { StoreCall::new() };
    match prune_store(json, &call) {
        Ok(text) => crate::answer::answer(&text, 0),
        Err(e) => super::problem(Report { set_aside: call.set_aside_to_name(), ..Default::default() }, &e, json, false),
    }
}

fn prune_store(json: bool, call: &StoreCall) -> Result<String, String> {
    prune_in(crate::context::open_context(true)?, json, call)
}

fn prune_in(ctx: crate::context::Context, json: bool, call: &StoreCall) -> Result<String, String> {
    ctx.evaluator.set_up()?;
    let db = store_opened(&ctx, OpenMode::Write, call).map_err(|e| not_ready(&e.to_string()))?;
    let prune = live(with_prune_context(&ctx, None, cjin_procedure::prune_request)?)?;
    let pruned = db.prune_all(&prune).map_err(|e| not_ready(&Unusable::of(&e).map_or(e, |u| u.reason)))?;
    Ok(prune_said(&pruned, json, call.set_aside_to_name()))
}

fn live(prune: Prune) -> Result<Prune, String> {
    if prune.live.is_none() {
        return Err(not_ready("git did not name the live folders and branches, so prune cannot tell what rule 12.5 keeps"));
    }
    Ok(prune)
}

fn not_ready(why: &str) -> String {
    tool_fault(cjin_cases::STORE_NOT_READY, "the same command once the store is ready",
        &format!("store not ready, nothing removed: {why}"))
}

#[cfg(test)]
#[path = "prune_tests.rs"]
mod tests;
