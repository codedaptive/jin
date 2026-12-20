use crate::context::open_context_with;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_cases::{TestKind, ToolFault};
use cjin_procedure::Runners as _;
use cjin_ting::Ting;
use std::collections::BTreeSet;

pub(crate) type Unplaced = std::collections::BTreeMap<String, Vec<(String, Option<String>)>>;

pub(crate) fn listed_test_files(ting: &(dyn Ting + Sync), known: &BTreeSet<String>, config: &cjin_cases::JinConfig)
    -> Result<(BTreeSet<String>, Vec<String>, Unplaced), String> {
    let ctx = open_context_with(true, Some(config.clone()))?;
    let call = StoreCall::new();
    let store = store_memory::Memory::default().with_deadline(call.deadline());
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::for_listing(&ctx, &events, ting);
    let current = |row: &cjin_rows::Row| cjin_rows::RowSource::current(&ctx.evaluator, row);
    let found = cjin_discovery::discover_all(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &store,
    );
    runners.finish();
    let (tests, _, _, refused) = found?;
    if let Some(stop) = stop_of(&refused) {
        return Err(stop);
    }
    remember(&ctx, &refused, &call)?;
    if let Some(fatal) = &refused.fatal {
        return Ok((BTreeSet::new(), vec![format!("a runner's listing failed: {fatal}")], Unplaced::new()));
    }
    let mut files = BTreeSet::new();
    let mut unplaced = Unplaced::new();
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
        files.insert(file);
    }
    let failed = listing_failures(&ctx.config.runners, &refused)?;
    Ok((files, failed, unplaced))
}

pub(super) fn stop_of(refused: &cjin_discovery::Refused) -> Option<String> {
    let (_, stop) = refused.stopped.as_ref()?;
    Some(refused.fatal.as_ref().filter(|fatal| fatal.starts_with("1:")).unwrap_or(stop).clone())
}

pub(super) fn listing_failures(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Result<Vec<String>, String> {
    let mut first_fault = None;
    let mut lines = Vec::new();
    for source in &refused.failed {
        let name = source.split(':').next().unwrap_or(source);
        let kind = runners.iter().find(|r| r.name == name).map_or(name, |r| r.kind.as_str());
        if let Some((_, message)) = refused.faulted.iter().find(|(root, _)| root == source) {
            let fault = ToolFault::from_text(message);
            let cause = if fault.is_some() {
                message.trim_end_matches(['\r', '\n']).rsplit_once('\n').map_or("", |(text, _)| text.trim_end_matches('\r'))
            } else {
                message.as_str()
            };
            first_fault.get_or_insert_with(|| fault.unwrap_or_else(ToolFault::internal));
            lines.push(format!("the {kind} runner's listing failed: {source}: {cause}"));
        } else {
            let why = refused.messages.iter().find(|m| m.starts_with(source.as_str())).unwrap_or(source);
            lines.push(format!("the {kind} runner's listing failed: {why}"));
        }
    }
    match first_fault {
        Some(fault) => Err(fault.error(&lines.join("\n"))),
        None => Ok(lines),
    }
}

fn remember(ctx: &crate::context::Context, refused: &cjin_discovery::Refused, call: &StoreCall) -> Result<(), String> {
    use cjin_repo::Repository as _;
    let states = cjin_repo_git::Git.file_states(&ctx.repo.top).map_err(crate::git_fault::git_fault)?;
    with_store(ctx, OpenMode::Write, call, &mut |db| {
        for (source, why) in remembered(&ctx.config.runners, refused) {
            cjin_procedure::remember_listing(db, &states, &source, why.as_deref())?;
        }
        Ok(())
    })
}

pub(super) fn remembered(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Vec<(String, Option<String>)> {
    if refused.stopped.is_some() {
        return Vec::new();
    }
    let mut entries = Vec::new();
    for runner in runners {
        for root in &runner.roots {
            let source = format!("{}:{}", runner.name, root.path);
            if !refused.visited.contains(&source) || refused.faulted.iter().any(|(root, _)| root == &source) {
                continue;
            }
            let why = refused.failed.contains(&source).then(|| {
                refused.messages.iter().find(|m| m.starts_with(source.as_str())).cloned()
                    .unwrap_or_else(|| format!("{source}: its listing failed"))
            });
            entries.push((source, why));
        }
    }
    entries
}
