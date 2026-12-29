use super::ending_last::ending_last;
use super::init_kept::init_kept;
use super::listed::Listed;
use super::listed_files::listed_files;
use super::listing_failed_line::listing_failed_line;
use super::listing_findings::listing_findings;
use super::listing_stop::listing_stop;
use super::met_fault_ending::met_fault_ending;
use super::stop_outranked::stop_outranked;
use super::unkept_named::unkept_named;
use crate::context::{open_context_with, Context, FailedRoots};
use crate::store_call::StoreCall;
use crate::with_call::with_call;
use crate::with_prune_context::with_prune_context;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_cases::TestCase;
use cjin_procedure::Runners as _;
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_store::CallKind;
use cjin_ting::Ting;
use std::collections::BTreeSet;

pub(crate) type Unplaced = std::collections::BTreeMap<String, Vec<(String, Option<String>)>>;

pub(crate) fn listed_test_files(ting: &(dyn Ting + Sync), known: &BTreeSet<String>, config: (cjin_cases::JinConfig, FailedRoots))
    -> (Result<Listed, RunFault>, Vec<String>) {
    let mut feedback = Vec::new();
    let listed = open_context_with(true, Some(config)).and_then(|ctx| listed_in(ctx, ting, known, &mut feedback));
    crate::removal_findings::removal_findings(&mut feedback);
    (listed, feedback)
}

fn listed_in(ctx: Context, ting: &(dyn Ting + Sync), known: &BTreeSet<String>, feedback: &mut Vec<String>)
    -> Result<Listed, RunFault> {
    use cjin_repo::Repository as _;
    ctx.evaluator.set_up()?;
    let states = cjin_repo_git::Git.file_states(&ctx.repo.top).map_err(cjin_procedure::git_fault);
    let head = cjin_repo_git::Git.head(&ctx.repo.top).map_err(cjin_procedure::git_fault);
    let call = StoreCall::new();
    let store = store_memory::Memory::default().with_deadline(call.deadline());
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::for_listing(&ctx, &events, ting);
    let current = |row: &cjin_rows::Row| cjin_rows::RowSource::current(&ctx.evaluator, row);
    let found = cjin_discovery::discover_picked(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &store, &|_| false,
    );
    runners.finish();
    let (tests, _, _, refused) = found?;
    let remembered = match remember(
        &ctx, (&refused, &store), &call, &runners, (states, head), &|| cjin_runner::launch_refused().is_some(), feedback,
    ) {
        Ok(()) => Ok(None),
        Err(stop @ RunFault::Stopped(..)) => Ok(Some(stop)),
        Err(error) => Err(error),
    };
    let named = listing_findings(&refused, feedback);
    feedback.extend(named);
    let mut unkept = unkept_named(&refused);
    unkept.retain(|line| !feedback.contains(line));
    feedback.extend(unkept);
    let pruned = remembered?;
    let line = |source: &String| {
        let name = source.split(':').next().unwrap_or(source);
        let kind = ctx.config.runner(name).map_or(name, |r| r.kind.as_str());
        listing_failed_line(kind, source, &refused.listing_why(source))
    };
    if let Some(stop) = listing_stop(&refused, pruned) {
        return Err(stop_outranked(&refused, stop, &line, feedback));
    }
    if let Some(source) = refused.fatal.as_ref().and(refused.fatal_source.as_ref()) {
        let lines: Vec<String> = ending_last(&refused.failed, source).into_iter().map(line).collect();
        return Err(format!("1:{}", lines.join("\n")).into());
    }
    if let Some(ending) = met_fault_ending(&refused, &line) {
        return Err(ending);
    }
    let file_of = |case: &TestCase| {
        ctx.config.runner(&case.runner).map(|config| {
            let runner = runners.runner(&config.kind);
            runner.file_of(case).map(|file| {
                let module = runner.is_test_module(&file);
                (file, module)
            })
        })
    };
    let holder_of = |case: &TestCase| {
        ctx.config.runner(&case.runner).and_then(|config| runners.runner(&config.kind).holder_of(case))
    };
    let (files, unplaced, held) = listed_files(tests, known, &file_of, &holder_of)?;
    Ok((files, refused.failed.iter().map(line).collect(), unplaced, held, refused.unreadable.iter().cloned().collect()))
}

fn remember(
    ctx: &Context, listed: (&cjin_discovery::Refused, &dyn cjin_store::Inventories),
    call: &StoreCall, runners: &dyn cjin_procedure::Runners,
    reads: (Result<cjin_repo::FileStates, RunFault>, Result<Option<String>, RunFault>),
    launch_refused: &dyn Fn() -> bool, feedback: &mut Vec<String>,
) -> Result<(), RunFault> {
    let (refused, listing_store) = listed;
    let (states, head) = reads;
    let kept = init_kept(&ctx.config.runners, refused);
    if kept.is_empty() {
        return Ok(());
    }
    let states = states?;
    with_store(ctx, OpenMode::Write, call, &mut |db| {
        let (result, lines) = with_call(db, Some(CallKind::Init), &ctx.repo.top, || head.clone(), || {
            let copies = kept.iter().map(|(source, _)| listing_store.inventories_of(source)).collect::<Result<Vec<_>, _>>()?;
            for ((source, why), inventories) in kept.iter().zip(copies) {
                cjin_procedure::remember_listing(db, &states, source, why.as_deref())?;
                for inv in inventories {
                    if let Some(failure) = inv.failure.as_deref() {
                        db.save_failed_inventory(source, &inv.key, &inv.rows, failure)?;
                    }
                }
            }
            if refused.stopped.is_none() && !launch_refused() {
                let mut said = Report::default();
                with_prune_context(ctx, Some(runners), |prune| {
                    crate::prune_ended::prune_ended(crate::prune_saved::prune_saved(prune, db, call, &mut said))
                })?;
                feedback.extend(said.findings);
            }
            Ok(())
        });
        feedback.extend(lines);
        result
    })
}

#[cfg(test)]
#[path = "init_listed_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "init_listed_head_tests.rs"]
mod init_listed_head_tests;
