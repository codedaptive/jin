//! The test files of a repository as its runners list them, for `cjin init`.
use crate::context::open_context;
use cjin_cases::TestKind;
use cjin_procedure::Runners as _;
use cjin_ting::Ting;
use std::collections::BTreeSet;

/// The files the runners of `jin.toml` list tests in, each runner's roots listed as `prove` lists them (stored
/// nowhere: each listing is made again by the next `prove`). A file of product code holding tests (a Cargo unit or doc
/// test) is no test file. Also the runner kinds whose listing failed, each with why: their test files are not known.
pub(crate) fn listed_test_files(ting: &(dyn Ting + Sync)) -> Result<(BTreeSet<String>, Vec<(String, String)>), String> {
    let ctx = open_context(true)?;
    let store = store_memory::Memory::default();
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::new(&ctx, &store, &events, ting);
    let current = |row: &cjin_rows::Row| cjin_rows::RowSource::current(&ctx.evaluator, row);
    let found = cjin_discovery::discover_all(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &store,
    );
    runners.finish();
    let (tests, _, _, refused) = found?;
    let mut files = BTreeSet::new();
    for case in tests {
        if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "doc") {
            continue;
        }
        let Some(config) = ctx.config.runner(&case.runner) else { continue };
        files.insert(runners.runner(&config.kind).file_of(&case)?);
    }
    let failed = refused.failed.iter().map(|source| {
        let name = source.split(':').next().unwrap_or(source);
        let kind = ctx.config.runner(name).map_or(name, |r| r.kind.as_str()).to_string();
        let why = refused.messages.iter().find(|m| m.starts_with(source.as_str())).cloned().unwrap_or_else(|| source.clone());
        (kind, why)
    }).collect();
    Ok((files, failed))
}
