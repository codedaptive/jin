use super::init_kept::init_kept;
use super::listed::Listed;
use super::listing_stop::listing_stop;
use crate::context::{open_context_with, Context, FailedRoots};
use crate::store_call::StoreCall;
use crate::with_call::with_call;
use crate::with_prune_context::with_prune_context;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_cases::TestKind;
use cjin_procedure::Runners as _;
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_store::CallKind;
use cjin_ting::Ting;
use std::collections::{BTreeMap, BTreeSet};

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
    ctx.evaluator.set_up()?;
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
    remember(&ctx, &refused, &call, &runners, feedback)?;
    if let Some(stop) = listing_stop(&refused) {
        return Err(stop);
    }
    let line = |source: &String| {
        let name = source.split(':').next().unwrap_or(source);
        let kind = ctx.config.runner(name).map_or(name, |r| r.kind.as_str());
        let prefix = format!("{source}: ");
        let why = refused.faulted.iter().find(|(s, _)| s == source).map(|(_, reason)| format!("{prefix}{reason}"))
            .or_else(|| refused.messages.iter().find(|m| m.starts_with(&prefix)).cloned())
            .unwrap_or_else(|| source.clone());
        format!("the {kind} runner's listing failed: {why}")
    };
    if let Some(fatal) = &refused.fatal {
        if fatal.starts_with("1:") {
            return Err(fatal.clone().into());
        }
        return Ok((BTreeSet::new(), vec![format!("a runner's listing failed: {fatal}")], Unplaced::new(), BTreeMap::new()));
    }
    if let Some((first, _)) = refused.faulted.first() {
        let lines: Vec<String> = refused.failed.iter().filter(|s| *s != first).chain([first]).map(line).collect();
        return Err(format!("4:{}", lines.join("\n")).into());
    }
    let mut files = BTreeSet::new();
    let mut unplaced = Unplaced::new();
    let mut held = BTreeMap::<String, BTreeSet<String>>::new();
    for case in tests {
        if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "doc") {
            continue;
        }
        let Some(config) = ctx.config.runner(&case.runner) else { continue };
        let file = runners.runner(&config.kind).file_of(&case)?;
        let module = runners.runner(&config.kind).is_test_module(&file);
        if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin") && !known.contains(&file) && !module {
            continue;
        }
        if file.ends_with('/') {
            let holder = runners.runner(&config.kind).holder_of(&case);
            unplaced.entry(file.clone()).or_default().push((case.id.clone(), holder));
        }
        held.entry(file.clone()).or_default().insert(case.id.clone());
        files.insert(file);
    }
    Ok((files, refused.failed.iter().map(line).collect(), unplaced, held))
}

fn remember(
    ctx: &Context, refused: &cjin_discovery::Refused, call: &StoreCall, runners: &dyn cjin_procedure::Runners,
    feedback: &mut Vec<String>,
) -> Result<(), RunFault> {
    use cjin_repo::Repository as _;
    let kept = init_kept(&ctx.config.runners, refused);
    if kept.is_empty() {
        return Ok(());
    }
    let states = cjin_repo_git::Git.file_states(&ctx.repo.top).map_err(cjin_procedure::git_fault)?;
    with_store(ctx, OpenMode::Write, call, &mut |db| {
        let head = || cjin_repo_git::Git.head(&ctx.repo.top).map_err(cjin_procedure::git_fault);
        let (result, lines) = with_call(db, Some(CallKind::Init), &ctx.repo.top, head, || {
            for (source, why) in &kept {
                cjin_procedure::remember_listing(db, &states, source, why.as_deref())?;
            }
            let mut said = Report::default();
            with_prune_context(ctx, Some(runners), |prune| crate::prune_saved::prune_saved(prune, db, call, &mut said))?;
            feedback.extend(said.findings);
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
