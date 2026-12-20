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
    let found = cjin_discovery::discover_all(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &store,
    );
    runners.finish();
    let (tests, _, _, refused) = found?;
    if let Some(stop) = super::init_stop::init_stop(&ctx.config.runners, &refused) {
        return Err(stop);
    }
    remember(&ctx, &refused, &call)?;
    let failed = super::init_failures::init_failures(&ctx.config.runners, &refused)?;
    if refused.fatal.is_some() {
        return Ok((BTreeSet::new(), failed, Unplaced::new()));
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
    Ok((files, failed, unplaced))
}

fn remember(ctx: &crate::context::Context, refused: &cjin_discovery::Refused, call: &StoreCall) -> Result<(), String> {
    use cjin_repo::Repository as _;
    let states = cjin_repo_git::Git.file_states(&ctx.repo.top).map_err(crate::git_fault::git_fault)?;
    with_store(ctx, OpenMode::Write, call, &mut |db| {
        for (source, why) in super::init_remembered::init_remembered(&ctx.config.runners, refused) {
            cjin_procedure::remember_listing(db, &states, &source, why.as_deref())?;
        }
        Ok(())
    })
}
