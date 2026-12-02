//! wired_run: what `ccjin run` does through the checks, runners and receipts crates (spec s6 `ccjin run`, s7, s8, s11).
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::first_left_out::first_left_out;
use super::index_paths::index_paths;
use super::left_out_fix::left_out_fix;
use super::left_out_paths::left_out_paths;
use super::problem_from_checks::problem_from_checks;
use super::run_one::run_one;
use super::seam_error_from_git::seam_error_from_git;
use super::{RunOutcome, SeamError};
use crate::args::RunArgs;
use crate::proof::{select_checks, selection_cover};
use crate::record::adhoc_check;
use ccvcslib::{GitVcs, Vcs};
use checks::Check;
use std::path::Path;

/// The checks `args` selects in the repository holding `folder`, each answered or run in order (`run_one`), with
/// one report each and the saving's counts. `ccjin run -- <command>` runs that command alone as a check covering the
/// whole repository, which needs no check file and is not read from one; its receipt stays in the store (spec s4).
/// Any problem in the check files is the answer, and no check selected is an empty answer. A selected check whose
/// `covers` or `also` take in a path the folder's sparse patterns leave out refuses the whole run (spec s8): no check
/// runs. In all three nothing is opened or written. Otherwise the store `.jin/` is opened, made when missing, and the
/// outcome names its root.
pub(crate) fn wired_run(folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError> {
    let (top, selected, files, local) = match &args.adhoc {
        Some(words) => (
            GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?,
            vec![adhoc_check(words)],
            Vec::new(),
            true,
        ),
        None => {
            let d = declared_checks(folder)?;
            if !d.checked.problems.is_empty() {
                return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
            }
            let index = index_paths(&d)?;
            let reader = DiskReader { top: d.top.clone(), paths: d.paths.clone() };
            let cover = |c: &Check| selection_cover(c, &reader);
            let selected: Vec<Check> =
                select_checks(&d.checked.checks, &args.selectors, args.level.as_deref(), &index, &cover)
                    .into_iter()
                    .cloned()
                    .collect();
            if !selected.is_empty() {
                let left_out = left_out_paths(&d.top)?;
                let package = |c: &Check| checks::package_cover(c, &reader).ok();
                if let Some((check, path)) = first_left_out(&selected, &left_out, &package) {
                    let fix = left_out_fix(&path, d.top.join(".jj").is_dir(), procio::which("mr").is_some());
                    return Err(SeamError::LeftOut { check, path, fix });
                }
            }
            (d.top, selected, d.files, false)
        }
    };
    if selected.is_empty() {
        return Ok(RunOutcome::default());
    }
    let mut store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let mut outcome = RunOutcome::default();
    for check in &selected {
        let (report, count) = run_one(check, &files, &top, &mut store, args, local);
        outcome.reports.push(report);
        outcome.counts.extend(count);
    }
    outcome.top = Some(top);
    Ok(outcome)
}
