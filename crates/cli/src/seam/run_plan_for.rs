//! run_plan_for: how one check of `ccjin run` is to run, when a run is what it needs (spec s9, s13 `--failed`).
use super::run_plan::RunPlan;
use crate::args::RunArgs;
use crate::run_step;
use checks::{Check, CheckIndex};
use receipts::{Dispute, Narrowing, Receipt, RunScope};
use runners::CoveredCode;
use std::collections::BTreeMap;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(super) fn run_plan_for<'a, 'f>(
    check: &'a Check,
    index: &'a CheckIndex<'f>,
    top: &'a Path,
    covered: CoveredCode,
    package: Option<Vec<String>>,
    latest: Option<&Receipt>,
    dispute: Option<Dispute>,
    args: &RunArgs,
    local: bool,
    narrowing: &'a Narrowing,
    caller_env: BTreeMap<String, Option<String>>,
) -> Result<RunPlan<'a, 'f>, String> {
    let names: Vec<String> = match (args.failed, latest) {
        (true, Some(latest)) => latest.tests.failures.iter().map(|failure| failure.name.clone()).collect(),
        _ => Vec::new(),
    };
    if args.failed && names.is_empty() {
        let words: &[String] = if local { &check.run } else { &[] };
        return Err(format!("no failing tests on record: {}", run_step(&check.id, words, &[])));
    }
    Ok(RunPlan {
        check,
        index,
        top,
        covered,
        package,
        names,
        scope: match (args.failed, local) {
            (true, _) => RunScope::Failed,
            (false, true) => RunScope::NoCheckFile,
            (false, false) => RunScope::Whole,
        },
        sealed: args.sealed,
        last_list: latest.map(|latest| latest.tests.list.clone()),
        settles: dispute.map_or_else(Vec::new, |dispute| dispute.receipts.into_iter().map(|r| r.id).collect()),
        live: args.live,
        narrowing,
        caller_env,
    })
}
