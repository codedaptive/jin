//! The test files of a repository as its runners list them, for `cjin init`.
use crate::context::open_context_with;
use cjin_cases::TestKind;
use cjin_procedure::Runners as _;
use cjin_ting::Ting;
use std::collections::BTreeSet;

pub(crate) type Unplaced = std::collections::BTreeMap<String, Vec<(String, Option<String>)>>;

pub(crate) fn listed_test_files(ting: &(dyn Ting + Sync), known: &BTreeSet<String>, config: &cjin_cases::JinConfig)
    -> Result<(BTreeSet<String>, Vec<String>, Unplaced), String> {
    let ctx = open_context_with(true, Some(config.clone()))?;
    let store = store_memory::Memory::default();
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::for_listing(&ctx, &events, ting);
    let current = |row: &cjin_rows::Row| cjin_rows::RowSource::current(&ctx.evaluator, row);
    let tracked = |name: &str| cjin_rows::RowSource::tracked(&ctx.evaluator, name);
    let found = cjin_discovery::discover_listed(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &tracked, &store,
    );
    runners.finish();
    let (tests, _, _, refused) = found?;
    for line in &refused.untracked {
        eprintln!("cjin init: {line}");
    }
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
