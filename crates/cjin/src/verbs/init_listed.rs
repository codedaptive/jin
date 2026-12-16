//! The test files of a repository as its runners list them, for `cjin init`.
use crate::context::open_context_with;
use cjin_cases::TestKind;
use cjin_procedure::Runners as _;
use cjin_ting::Ting;
use std::collections::BTreeSet;

/// The files the runners of `config` (`jin.toml` as `cjin init` will write it) list tests in (ruling 64), each runner's roots listed as `prove` lists them
/// (stored nowhere: each listing is made again by the next `prove`). A file holding Cargo unit tests counts only when
/// Ting also lists it as a test file (`known`): otherwise it is product code holding tests, which runs with no
/// declaration (ruling 19); a doc test's file never counts. Also the runner kinds whose listing failed, each with why:
/// their test files are not known, each said as one line.
/// Also, for each test target's folder (`<folder>/`) holding tests Ting could not place in a file (ruling 81), each such
/// test with the one source of its target that may hold it, when the build and Ting's index leave only one (ruling
/// 89).
pub(crate) type Unplaced = std::collections::BTreeMap<String, Vec<(String, Option<String>)>>;

pub(crate) fn listed_test_files(ting: &(dyn Ting + Sync), known: &BTreeSet<String>, config: &cjin_cases::JinConfig)
    -> Result<(BTreeSet<String>, Vec<String>, Unplaced), String> {
    let ctx = open_context_with(true, Some(config.clone()))?;
    let store = store_memory::Memory::default();
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::for_listing(&ctx, &events, ting);
    let current = |row: &cjin_rows::Row| cjin_rows::RowSource::current(&ctx.evaluator, row);
    let found = cjin_discovery::discover_all(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &store,
    );
    runners.finish();
    let (tests, _, _, refused) = found?;
    remember(&ctx, &refused)?;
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
    let failed = refused.failed.iter().map(|source| {
        let name = source.split(':').next().unwrap_or(source);
        let kind = ctx.config.runner(name).map_or(name, |r| r.kind.as_str()).to_string();
        let why = refused.messages.iter().find(|m| m.starts_with(source.as_str())).cloned().unwrap_or_else(|| source.clone());
        format!("the {kind} runner's listing failed: {why}")
    }).collect();
    Ok((files, failed, unplaced))
}

/// Keeps in Jin's store, for each runner root `init` listed, whether its tests could be listed for its files now (ruling
/// 78): a plan made right after a failed `init` then refuses for that root, with no proof needed first.
fn remember(ctx: &crate::context::Context, refused: &cjin_discovery::Refused) -> Result<(), String> {
    use cjin_repo::Repository as _;
    let db = cjin_store_db::open_store(&ctx.state_folder, &ctx.repo.id, ccsrv_db::OpenMode::Write).map_err(|e| format!("4:{e}"))?;
    let states = cjin_repo_git::Git.file_states(&ctx.repo.top).map_err(|e| format!("4:{e}"))?;
    for runner in &ctx.config.runners {
        for root in &runner.roots {
            let source = format!("{}:{}", runner.name, root.path);
            if !refused.visited.contains(&source) {
                continue;
            }
            let why = refused.failed.contains(&source).then(|| {
                refused.messages.iter().find(|m| m.starts_with(source.as_str())).cloned().unwrap_or_else(|| format!("{source}: its listing failed"))
            });
            cjin_procedure::remember_listing(&db, &states, &source, why.as_deref())?;
        }
    }
    Ok(())
}
