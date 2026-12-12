use super::store_mode::store_mode;
use super::not_receipts_of::not_receipts_of;
use super::outside_reads::OutsideReads;
use super::problem_from_checks::problem_from_checks;
use super::run_one::run_one;
use super::seam_error_from_git::seam_error_from_git;
use super::selected_checks::selected_checks;
use super::{RunOutcome, SeamError};
use crate::args::RunArgs;
use crate::proof::problem_from_refused;
use crate::record::adhoc_check;
use ccvcslib::{GitVcs, Vcs};
use checks::CheckIndex;
use std::path::Path;

pub(crate) fn wired_run(folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError> {
    let (top, selected, files, local, mut first_read) = match &args.adhoc {
        Some(words) => (
            GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?,
            vec![adhoc_check(words)],
            Vec::new(),
            true,
            None,
        ),
        None => {
            let (top, selected, files, first_read) =
                selected_checks(folder, &args.selectors, args.level.as_deref())?;
            (top, selected, files, false, first_read)
        }
    };
    if selected.is_empty() {
        return Ok(RunOutcome::default());
    }
    let index = CheckIndex::new(&files);
    let mut store = receipts::open_store_mode(&top, store_mode(&index, &[]))
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let mut outcome = RunOutcome::default();
    let mut reads = OutsideReads::default();
    let refused = if local { Vec::new() } else { store.refused_files() };
    for check in &selected {
        let not_receipts = not_receipts_of(&refused, &check.id);
        if !not_receipts.is_empty() {
            let named = |e| problem_from_checks(&problem_from_refused(&top, e));
            outcome.problems.extend(not_receipts.into_iter().map(named));
            continue;
        }
        let (report, count) = run_one(check, &index, &top, &mut store, args, local, first_read.take(), &mut reads);
        outcome.reports.push(report);
        outcome.counts.extend(count);
    }
    outcome.top = Some(top);
    Ok(outcome)
}
