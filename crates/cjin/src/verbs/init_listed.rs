//! The test files of a repository as its runners list them, for `cjin init`.
use crate::context::open_context;
use cjin_cases::TestKind;
use cjin_procedure::Runners as _;
use cjin_ting::Ting;
use std::collections::BTreeSet;

/// The files the runners of `jin.toml` list tests in (ruling 64), each runner's roots listed as `prove` lists them
/// (stored nowhere: each listing is made again by the next `prove`). A file holding Cargo unit tests counts only when
/// Ting also lists it as a test file (`known`): otherwise it is product code holding tests, which runs with no
/// declaration (ruling 19); a doc test's file never counts. Also the runner kinds whose listing failed, each with why:
/// their test files are not known, each said as one line.
pub(crate) fn listed_test_files(ting: &(dyn Ting + Sync), known: &BTreeSet<String>) -> Result<(BTreeSet<String>, Vec<String>), String> {
    let ctx = open_context(true)?;
    let store = store_memory::Memory::default();
    let events = |_| (Default::default(), false);
    let runners = crate::runners::Runners::new(&ctx, &store, &events, ting, 1);
    let current = |row: &cjin_rows::Row| cjin_rows::RowSource::current(&ctx.evaluator, row);
    let found = cjin_discovery::discover_all(
        &ctx.config.runners, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, &store,
    );
    runners.finish();
    let (tests, _, _, refused) = match found {
        Ok(found) => found,
        Err(e) if e.starts_with("4:") => return Err(e),
        Err(e) => return Ok((BTreeSet::new(), vec![format!("a runner's listing failed: {e}")])),
    };
    let mut files = BTreeSet::new();
    for case in tests {
        if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "doc") {
            continue;
        }
        let Some(config) = ctx.config.runner(&case.runner) else { continue };
        let file = runners.runner(&config.kind).file_of(&case)?;
        if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit") && !known.contains(&file) {
            continue;
        }
        files.insert(file);
    }
    let failed = refused.failed.iter().map(|source| {
        let name = source.split(':').next().unwrap_or(source);
        let kind = ctx.config.runner(name).map_or(name, |r| r.kind.as_str()).to_string();
        let why = refused.messages.iter().find(|m| m.starts_with(source.as_str())).cloned().unwrap_or_else(|| source.clone());
        format!("the {kind} runner's listing failed: {why}")
    }).collect();
    Ok((files, failed))
}
