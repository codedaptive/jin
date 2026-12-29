use super::help::USAGE;
use super::prune_said::prune_said;
use crate::store_call::StoreCall;
use crate::store_opened::store_opened;
use crate::tool_fault::tool_fault;
use crate::with_prune_context::with_prune_context;
use ccsrv_db::OpenMode;
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_store::{History, OpenError, Prune, Pruned, Unusable};
use cjin_store_db::Database;

pub(super) fn prune(args: &[String]) -> i32 {
    let json = match args {
        [] => false,
        [flag] if flag == "--json" => true,
        _ => return super::command_error(&tool_fault(
            "usage", "cjin prune --help", &format!("prune takes only --json.\n{USAGE}"),
        ).into()),
    };
    let call = if json { StoreCall::reporting() } else { StoreCall::new() };
    let mut findings = Vec::new();
    match prune_store(json, &call, &mut findings) {
        Ok(text) => crate::answer::answer(&text, 0),
        Err(e) => super::problem(
            Report { set_aside: call.set_aside_to_name(), findings, ..Default::default() }, &e, json, false, &|_| {},
        ),
    }
}

fn prune_store(json: bool, call: &StoreCall, findings: &mut Vec<String>) -> Result<String, RunFault> {
    let ctx = crate::context::open_context(true)?;
    crate::first_commit::first_commit(&ctx.repo)?;
    prune_context(ctx, json, call, findings)
}

fn prune_context(
    ctx: crate::context::Context, json: bool, call: &StoreCall, findings: &mut Vec<String>,
) -> Result<String, RunFault> {
    ctx.evaluator.set_up()?;
    let opened = store_opened(&ctx, OpenMode::Write, call);
    prune_in(opened, call, findings, |db, findings| {
        let pruned = prune_attempt(&ctx, &db, findings);
        findings.extend(call.unread_findings(db.unread_calls()));
        Ok(prune_said(&pruned?, findings, json, call.set_aside_to_name()))
    })
}

fn prune_attempt(
    ctx: &crate::context::Context, db: &Database, findings: &mut Vec<String>,
) -> Result<Pruned, RunFault> {
    let request = with_prune_context(ctx, None, cjin_procedure::prune_request)
        .map_err(|s| RunFault::Stopped(s.kind, s.text));
    crate::removal_findings::removal_findings(findings);
    let prune = live(request?)?;
    Ok(db.prune_all(&prune).map_err(|e| not_ready(&Unusable::of(&e).map_or(e, |u| u.reason)))?)
}

fn prune_in(
    opened: Result<Database, OpenError>, call: &StoreCall, findings: &mut Vec<String>,
    on_open: impl FnOnce(Database, &mut Vec<String>) -> Result<String, RunFault>,
) -> Result<String, RunFault> {
    let db = opened.map_err(|error| {
        findings.extend(call.unread_findings(error.unread_calls().to_vec()));
        not_ready(&error.to_string())
    })?;
    on_open(db, findings)
}

fn live(prune: Prune) -> Result<Prune, String> {
    if prune.live.is_none() {
        return Err(not_ready("git did not name the live folders and branches, so prune cannot tell what the store must keep"));
    }
    Ok(prune)
}

fn not_ready(why: &str) -> String {
    cjin_cases::ToolFault::store_not_ready().error(&format!("store not ready, nothing removed: {why}"))
}

#[cfg(test)]
#[path = "prune_tests.rs"]
mod tests;
