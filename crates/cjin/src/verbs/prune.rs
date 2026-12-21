use super::{help::USAGE, prune_said::prune_said};
use crate::context::open_context;
use crate::missing_reads::MissingReads;
use crate::runners::Runners;
use crate::store_call::{CallKind, StoreCall};
use crate::tool_fault::tool_fault;
use cjin_store::{History, Unusable};
use std::collections::BTreeSet;

pub(super) fn prune(args: &[String]) -> i32 {
    let json = match args {
        [] => false,
        [flag] if flag == "--json" => true,
        _ => return super::command_error(
            &tool_fault("usage", "cjin prune --help", &format!("prune takes only --json.\n{USAGE}")), false,
        ),
    };
    let run = || -> Result<String, String> {
        let ctx = open_context(true)?;
        let retry = "cjin prune once the store can be opened";
        let db = cjin_store_db::open_store(&ctx.state_folder, &ctx.repo.id, ccsrv_db::OpenMode::Write)
            .map_err(|e| tool_fault("store-unusable", retry, &format!("Jin cannot open its store: {e}.")))?;
        let call = StoreCall::new(CallKind::Prune);
        let reads = MissingReads::new(&db, &call);
        let events = |_| (BTreeSet::new(), false);
        let runners = Runners::new(&ctx, &ctx.evaluator, &reads, &events, None, 1, true);
        let prune = cjin_procedure::prune_request(&cjin_procedure::PruneContext {
            top: &ctx.repo.top, config: &ctx.config, repo: &cjin_repo_git::Git, runners: &runners,
        })?;
        if prune.live.is_none() {
            return Ok(prune_said(None, json));
        }
        let pruned = db.prune_all(&prune).map_err(|e| match Unusable::of(&e) {
            Some(u) => tool_fault("store-unusable", retry, &format!("Jin cannot use its store: {}.", u.reason)),
            None => e,
        })?;
        Ok(prune_said(Some(&pruned), json))
    };
    match run() {
        Ok(text) => crate::answer::answer(&text, 0),
        Err(e) => super::problem(Default::default(), &e, json, false),
    }
}
