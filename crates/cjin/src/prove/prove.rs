use super::{bound::Bound, ProveArgs};
use crate::context::{load_config, open_context_with, package_roots, Context};
use crate::{ending_kept::ending_kept, store_call::StoreCall, tool_fault::tool_fault, with_call::with_call};
use crate::{with_joined_runners::with_joined_runners, with_prune_context::with_prune_context, with_store::with_store};
use {ccsrv_db::OpenMode, cjin_cases::{ToolFault, WatchCall, WatchMode}, cjin_report::Report, cjin_store::{RunSettlement, Store}, cjin_ting_cli::CliTing};
use cjin_procedure::{Ask, DefaultBase, Proved, World};
use cjin_repo_git::{open_repo, Git};
use cjin_runner::{Allowance, Permit, RunFault};
use {notify::Watcher, std::{sync::atomic::AtomicBool, time::Instant}};
pub(crate) fn prove(args: &ProveArgs) -> i32 {
    let mut report = Report::default();
    let started = *crate::STARTED.get_or_init(Instant::now);
    if let Some(within) = args.within { cjin_runner::bound_invocation(started + within); }
    let bound = Bound::new(args.within, started);
    let mut proved = Proved::default();
    if let Err(fault) = prove_inner(args, &bound, &mut report, &mut proved).or_else(|fault| {
        let cut = super::bound_cut::bound_cut(fault, proved.launched,
            super::saved_progress::saved_progress(&report, proved.listings_saved))
            .map(|cause| super::work_left::work_left(&mut report, cause, &bound, proved.stopped));
        report.complete_ending(crate::SAVE_STATE.get().copied());
        cut
    }) {
        return crate::verbs::problem(report, &fault, args.json, true, &|report| super::count_line::count_line(args, report));
    }
    super::count_line::count_line(args, &mut report);
    crate::told_repeat::told_repeat(&mut report);
    crate::named_fault::named_fault(&mut report);
    crate::tool_fault_log::meet_report(&crate::tool_fault_log::FAULTS_MET, &report, crate::call_elapsed::call_elapsed(), started);
    crate::tool_fault_log::log_before_ending(&mut report);
    crate::answer::answer(&format!("{}\n", if args.json { report.json() } else { report.text() }), report.exit)
}
fn prove_inner(args: &ProveArgs, bound: &Bound, report: &mut Report, proved: &mut Proved) -> Result<(), RunFault> {
    let repo = open_repo(&std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?)?;
    crate::first_commit::first_commit(&repo)?;
    let config = load_config(&repo.top)?;
    if !config.levels.iter().any(|word| word == &args.level) { return Err(crate::context::unknown_level(&config, &args.level).into()); }
    if let Some(name) = &args.zone {
        if !config.zones.iter().any(|z| z.name == *name) {
            let names: Vec<&str> = config.zones.iter().map(|z| z.name.as_str()).collect();
            return Err(tool_fault("usage", "cjin prove --level <word> --zone <one of the zones listed>",
                &format!("jin.toml declares no zone {name} (zones: {}).", names.join(", "))).into());
        }
    }
    let (base, default) = match &args.base {
        Some(base) => (base.clone(), DefaultBase::None),
        None => super::default_base::default_base(&repo.top)?,
    };
    report.default_base = default.line(&base);
    let commit = super::base_commit::base_commit(report, || {
        resolve_base(&base, args.base.is_some(), || cjin_repo::Repository::commit_of(&Git, &repo.top, &base), Instant::now)
    })?;
    let expanded = package_roots(&Git, &repo.top, config)?;
    prove_in(open_context_with(!args.plan, Some(expanded))?, args, bound, (base, commit, default), report, proved)
}
fn resolve_base(
    base: &str, given: bool, lookup: impl FnOnce() -> cjin_repo::CommitAnswer, now: impl FnOnce() -> Instant,
) -> Result<String, cjin_runner::StepFault> {
    let answer = lookup();
    let met = now();
    super::found::found(answer, base, given, met)
}
fn prove_in(
    ctx: Context, args: &ProveArgs, bound: &Bound, (base, commit, default): (String, String, DefaultBase),
    report: &mut Report, proved: &mut Proved,
) -> Result<(), RunFault> {
    ctx.evaluator.set_up()?;
    let call = if args.json { StoreCall::reporting() } else { StoreCall::new() };
    let mut kept = None;
    let ended = with_store(&ctx, if args.plan { OpenMode::ReadOnly } else { OpenMode::Write }, &call, &mut |store, settlement| {
        (*report, kept) = (Report { default_base: default.line(&base), ..Report::default() }, None);
        let kind = super::prove_call_kind::prove_call_kind(args.plan);
        let head = || cjin_repo::Repository::head(&Git, &ctx.repo.top).map_err(cjin_procedure::git_fault);
        let (result, lines) = with_call(store, &call, kind, &ctx.repo.top, head, || {
            prove_with(args, bound, (base.clone(), commit.clone(), default), report, &ctx, store, settlement, &call, proved, &mut kept)
        });
        super::close_finding::close_finding(report, lines);
        result
    });
    report.set_aside = call.set_aside_to_name();
    if !args.plan { crate::removal_findings::removal_findings(&mut report.findings); }
    if ended.is_err() { kept = kept.or_else(|| ending_kept(report, call.unusable(), call.refusal().is_some())); }
    if let Some(kept) = kept { let _ = crate::SAVE_STATE.set(kept); }
    ended
}
fn prove_with(
    args: &ProveArgs, bound: &Bound, (base, commit, default_base): (String, String, DefaultBase), report: &mut Report, ctx: &Context,
    db: &(dyn Store + Sync), settlement: &(dyn RunSettlement + Sync), call: &StoreCall, proved: &mut Proved, kept: &mut Option<bool>,
) -> Result<(), RunFault> {
    let mode = ctx.config.watch.resolve(if args.plan { WatchCall::NoRun } else { WatchCall::Prove }).mode;
    let watching = match mode {
        WatchMode::Off => None,
        WatchMode::Legacy => {
            let changes = cjin_evaluator::watch::Changes::new(&ctx.repo.top)?.tracking(&ctx.tracked);
            let error = |e| format!("4:cannot watch {}: {e}", ctx.repo.top.display());
            let mut watch = notify::recommended_watcher(changes.clone()).map_err(error)?;
            watch.watch(&ctx.repo.top, notify::RecursiveMode::Recursive).map_err(error)?;
            changes.watch_marks(&mut watch, procio::own_start(), procio::sweep_temp).map(|()| Some((watch, changes)))?
        }
        WatchMode::Files | WatchMode::Directories => return Err(tool_fault("cannot-watch", "the same command once Jin supports the requested watch mode",
            &format!("cannot watch {} in {} mode: this Jin does not yet support that mode.", ctx.repo.top.display(), if mode == WatchMode::Files { "files" } else { "directories" })).into()),
    };
    let legacy = watching.as_ref().map(|(_, changes)| legacy_watcher::LegacyWatcher { changes });
    let events = legacy.as_ref().map(|watcher| watcher as &dyn cjin_rows::Watcher);
    let ting = CliTing::from_env(&ctx.repo.top).with_deadline(args.within.map(|within| bound.started + within));
    let (clock, checks_passed) = (move || bound.started.elapsed(), AtomicBool::new(false));
    let guard = crate::checks_guard::ChecksGuard(&checks_passed);
    let permit = Allowance::new(bound, &guard);
    with_joined_runners(ctx, db, call, events, Some(&ting), &clock, args.plan, Some(commit.clone()), mode, &permit, |runners, bounded| {
        let world = World {
            top: &ctx.repo.top, config: &ctx.config, store: db, ting: &ting, repo: &Git, runners,
            rows: &ctx.evaluator, platform: &cjin_evaluator::platform(), permit: &permit, checks_passed: &checks_passed,
            say: &|line| if !call.heard(line) { eprintln!("{line}"); },
        };
        let ask = Ask {
            level: args.level.clone(), zone: args.zone.clone(), base, commit,
            plan: args.plan, full: args.full, because: args.because.clone().unwrap_or_default(), jobs: args.jobs,
            include_ignored: args.include_ignored, default_base,
        };
        let prune = |report: &mut Report| with_prune_context(ctx, Some(runners), |prune| crate::prune_saved::prune_saved(prune, db, call, report));
        let (attempted, ended) = cjin_procedure::prove_within(&world, settlement, None, &ask, report, bounded);
        let stored = ended.as_ref().err().and_then(|error| {
            super::store_failed::store_failed(
                error, report.ran.len(), proved.stopped + attempted.stopped, proved.listings_saved + attempted.listings_saved,
                report.receipt_written,
            ).map(|(counted, cause)| (counted, cause, ToolFault::from_text(error.message())))
        });
        let build_stop = super::build_stop(args.plan, report);
        let carried = super::carry::carry(proved, attempted, ended, args.plan || build_stop || stored.is_some(), db, call, report);
        let proof = match (carried, stored) {
            (_, Some((counted, cause, fault))) => (counted, Some(cause), fault, false),
            (Ok(counted), None) => (counted, None, None, false),
            (Err(error), None) if build_stop => {
                let copy = Proved { faults: proved.faults.clone(), ..*proved };
                if super::finish_proof::finish_proof(args, bound, permit.first_granted(), report, ctx, db, call, (copy, None, None, true), kept) { prune(report).ok(); }
                return Err(error);
            }
            (Err(error), None) => {
                super::ended_feedback::ended_feedback(args, bound, permit.first_granted(), report, ctx, db, call, proved, &error);
                if !args.plan && !report.ran.is_empty() { prune(report).ok(); }
                return Err(error);
            }
        };
        if !super::finish_proof::finish_proof(args, bound, permit.first_granted(), report, ctx, db, call, proof, kept) { return Ok(()); }
        super::proof_pruned::proof_pruned(prune(report), report, bound, proved, *kept)
    })
}
#[path = "legacy_watcher.rs"] mod legacy_watcher;
#[cfg(test)] #[path = "bound_cut_tests.rs"] mod bound_cut_tests;
#[cfg(test)] #[path = "prove_tests.rs"] mod tests;
#[cfg(test)] #[path = "prove_head_tests.rs"] mod prove_head_tests;
