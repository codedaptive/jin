//! wired_run: what `ccjin run` does through the checks, runners and receipts crates (spec s6 `ccjin run`, s7, s8, s11).
//! No sibling unit test: it runs git and checks. The integration wired_run tests (integration::wired_run_tests)
//! prove it.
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

/// The checks `args` selects in the repository holding `folder`, each answered or run in order (`run_one`), with
/// one report each and the saving's counts. `ccjin run -- <command>` runs that command alone as a check covering the
/// whole repository, which needs no check file and is not read from one; its receipt stays in the store (spec s4).
/// Any problem in the check files is the answer, and no check selected is an empty answer. A selected check whose
/// cover takes in (`runners::takes_in`: `checks::in_cover`, less what its `ignore` takes out unless `also` names it) a
/// path the folder's sparse patterns leave out, or whose own `jin.toml` or
/// `validation/jin/` is left out, refuses the whole run (spec s7, s8; `selected_checks`): no check runs. In all three
/// nothing is opened or written. Otherwise the store `.jin/` is opened, made when missing, and the outcome names its
/// root. A declared check whose folder under validation/jin/ holds a file the store's index holds as not a receipt
/// (`not_receipts_of`) is not run: each such file is a problem in the outcome (spec s7, exit 2), and every other check
/// runs as usual. The folder read `selected_checks` made, when it made one, is the first run check's read, its covered
/// code and package paths made from it; every other check reads the folder itself at its start. One `CheckIndex` over
/// the check files serves every selected check, so each file is parsed at most once in the call. One `OutsideReads`
/// serves the call's answers from receipts with one read per outside input, and every read it keeps is dropped whenever
/// a check that runs reads its inputs fresh (spec s8); a run reads them before it takes its locks and again under them.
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
    let mut store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let mut outcome = RunOutcome::default();
    let index = CheckIndex::new(&files);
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
