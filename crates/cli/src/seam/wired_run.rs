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
use checks::{Check, Cover};
use std::path::Path;

/// The checks `args` selects in the repository holding `folder`, each answered or run in order (`run_one`), with
/// one report each and the saving's counts. `ccjin run -- <command>` runs that command alone as a check covering the
/// whole repository, which needs no check file and is not read from one; its receipt stays in the store (spec s4).
/// Any problem in the check files is the answer, and no check selected is an empty answer. A selected check whose
/// `covers` or `also` take in a path the folder's sparse patterns leave out, or whose own `jin.toml` or
/// `validation/jin/` is left out, refuses the whole run (spec s7, s8; `refuse_left_out`): no check runs. In all three
/// nothing is opened or written. Otherwise the store `.jin/` is opened, made when missing, and the outcome names its
/// root.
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
            refuse_left_out(&d.top, &selected)?;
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

/// Refuses the run with `SeamError::LeftOut` for the first of `selected` that takes in a path the folder at `top`
/// leaves out (`first_left_out`), naming the fix (`left_out_fix`). A path `@` does not hold is a deletion, not left
/// out, and is never refused. A package cover is resolved from every entry git sees, left-out ones included (read from
/// the commit or the index), so a left-out `Cargo.toml` still resolves it; those entries are read once, with a
/// whole-repository cover since they do not depend on the check, and only when a selected check has a package cover. A
/// package that cannot be resolved takes in nothing; a read that fails is `SeamError::Broke`.
fn refuse_left_out(top: &Path, selected: &[Check]) -> Result<(), SeamError> {
    let Some(first) = selected.first() else {
        return Ok(());
    };
    let left_out = left_out_paths(top)?;
    if left_out.is_empty() {
        return Ok(());
    }
    let entries = if selected.iter().any(|c| matches!(c.cover, Cover::Package(_))) {
        runners::cover::read_covered_code(&Check { cover: Cover::Repository, ..first.clone() }, top)
            .map_err(|e| {
                SeamError::Broke(format!("the folder's files cannot be read to resolve a package cover: {e}"))
            })?
            .entries
    } else {
        Vec::new()
    };
    let reader = runners::EntriesReader::new(&entries);
    let package = |c: &Check| match checks::resolve_package_cover(c, &reader) {
        Ok(paths) => Ok(Some(paths)),
        Err(e) if e.is_read_failure() => Err(e.to_string()),
        Err(_) => Ok(None),
    };
    match first_left_out(selected, &left_out, &package)
        .map_err(|e| SeamError::Broke(format!("the package a check covers cannot be read: {e}")))?
    {
        Some((check, path)) => {
            let fix = left_out_fix(&path, top.join(".jj").is_dir(), procio::which("mr").is_some());
            Err(SeamError::LeftOut { check, path, fix })
        }
        None => Ok(()),
    }
}
