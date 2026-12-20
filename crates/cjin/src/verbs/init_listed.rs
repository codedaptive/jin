use super::fatal_listing_line::fatal_listing_line;
use crate::context::open_context_with;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_cases::TestKind;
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
    let started = *crate::STARTED.get_or_init(std::time::Instant::now);
    let found = cjin_discovery::discover_all(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &store,
        &move || started.elapsed(),
    );
    runners.finish();
    let (tests, _, _, refused) = found?;
    remember(&ctx, &refused, &call)?;
    if let Some((source, message)) = &refused.fatal {
        return Ok((BTreeSet::new(), vec![fatal_listing_line(source, message)], Unplaced::new()));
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
    let failed = refused.failed.iter().map(|source| {
        let name = source.split(':').next().unwrap_or(source);
        let kind = ctx.config.runner(name).map_or(name, |r| r.kind.as_str()).to_string();
        let why = refused.messages.iter().find(|m| m.starts_with(source.as_str())).cloned().unwrap_or_else(|| source.clone());
        format!("the {kind} runner's listing failed: {why}")
    }).collect();
    Ok((files, failed, unplaced))
}

fn remember(ctx: &crate::context::Context, refused: &cjin_discovery::Refused, call: &StoreCall) -> Result<(), String> {
    use cjin_repo::Repository as _;
    let states = cjin_repo_git::Git.file_states(&ctx.repo.top).map_err(crate::git_fault::git_fault)?;
    with_store(ctx, OpenMode::Write, call, &mut |db| {
        for runner in &ctx.config.runners {
            for root in &runner.roots {
                let source = format!("{}:{}", runner.name, root.path);
                if !refused.visited.contains(&source) {
                    continue;
                }
                let why = refused.failed.contains(&source).then(|| {
                    refused.messages.iter().find(|m| m.starts_with(source.as_str())).cloned().unwrap_or_else(|| format!("{source}: its listing failed"))
                });
                cjin_procedure::remember_listing(db, &states, &source, why.as_deref())?;
            }
        }
        Ok(())
    })
}
