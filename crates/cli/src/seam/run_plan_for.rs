//! run_plan_for: how one check of `ccjin run` is to run, when a run is what it needs (spec s9, s13 `--failed`).
use super::run_plan::RunPlan;
use crate::args::RunArgs;
use crate::run_step;
use checks::{Check, CheckIndex};
use receipts::{Dispute, Narrowing, Receipt, RunScope};
use runners::CoveredCode;
use std::path::Path;

/// The plan for running `check`, with `index` over the check files it was read from, in the repository at `top` over
/// `covered`, with `package`, its package cover's paths worked out before the run (None for any other cover), carried
/// for its receipt. `latest` is the check's latest whole-run receipt of its definition on this platform, a
/// `not available` one passed over (spec s7, s13): its test list is the one the run is compared with, and with
/// `--failed` its failing tests are run by name; with none on record, or none failing, nothing is to run and the error
/// is why the check is unproven, naming the whole run of the check (`run_step`: by its words for a `local` run, else
/// by its id). A `--failed` run's scope is `Failed`; otherwise it is `NoCheckFile` for a `local` run (no check file)
/// and `Whole` for a declared one. The run settles `dispute`, naming its receipts in `settles`. `narrowing` carries the
/// outside state read before the run takes its locks: a run waited for answers it only under it.
// The arguments are what run_one has already read; a struct of them would repeat RunPlan's fields in another form.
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
    })
}
