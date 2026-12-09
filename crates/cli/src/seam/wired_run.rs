//! wired_run: what `ccjin run` does through the checks, runners and receipts crates (spec s6 `ccjin run`, s7, s8, s11).
//! No sibling unit test: it runs git and checks. The integration wired_run tests (integration::wired_run_tests)
//! prove it.
use super::run_one::run_one;
use super::seam_error_from_git::seam_error_from_git;
use super::selected_checks::selected_checks;
use super::{RunOutcome, SeamError};
use crate::args::RunArgs;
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
/// root. The folder read `selected_checks` made, when it made one, is the first check's read, its covered code and
/// package paths made from it; every other check reads the folder itself at its start. One `CheckIndex` over the
/// check files serves every selected check, so each file is parsed at most once in the call.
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
    for check in &selected {
        let (report, count) = run_one(check, &index, &top, &mut store, args, local, first_read.take());
        outcome.reports.push(report);
        outcome.counts.extend(count);
    }
    outcome.top = Some(top);
    Ok(outcome)
}
