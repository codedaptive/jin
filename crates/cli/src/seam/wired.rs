//! Wired: the seam of this build. It answers `checks` from the tracked check files, the paths git lists and the
//! paths in git's index that are not checked out (for cover globs that match no file, or only files not checked out)
//! and the files refused as receipts under validation/tensile/, `status` from the receipts the store knows of (under
//! `--here`, with this machine's tool versions asked likewise), `proven` at any commit from that commit alone (under
//! `--here`, with this machine's tool versions asked from the working folder), both counting only receipts validly
//! signed by the build that made them, `run` on unix by running each check through the runners crate and keeping its
//! receipt through the receipts crate, where no receipt answers, `show` from validation/tensile/ or the store, by
//! receipt id or by check (the receipt standing for its code now), with its test names when asked, `reproduce` on
//! unix by running a check again at a commit in a clean checkout and keeping the receipt that says what it repeated,
//! and `init` by proposing a tensile.toml from the build files when none is at the top, making validation/tensile/
//! and adding the .gitattributes line `validation/tensile/** -diff`.
use super::checks_answer::checks_answer;
use super::declared_checks::declared_checks;
use super::glob_notes::glob_notes;
use super::glob_problems::glob_problems;
use super::not_checked_out_paths::not_checked_out_paths;
use super::wired_init::wired_init;
use super::wired_proven::wired_proven;
#[cfg(unix)]
use super::wired_reproduce::wired_reproduce;
#[cfg(unix)]
use super::wired_run::wired_run;
use super::wired_show::wired_show;
use super::wired_status::wired_status;
use super::{InitOutcome, Proving, RunOutcome, SeamError, Shown};
use crate::args::{ProvenArgs, ReproduceArgs, RunArgs, ShowArgs, StatusArgs};
use crate::proof::problem_from_refused;
use crate::report::{CheckReport, ReproduceReport};
use std::path::Path;

/// The seam `tn` runs with.
pub struct Wired;

impl Proving for Wired {
    /// Every check in the tensile.toml files git tracks anywhere in the repository holding `folder`; an untracked
    /// check file is not read. A file a check names counts as in the repository when git tracks it or lists it as
    /// untracked and not ignored. Each .json file in a check's folder under validation/tensile/ that is not a
    /// receipt is a problem naming that file (spec s7). Each glob item of a check's `covers` that matches no path
    /// git lists there (tracked files on disk, not skip-worktree, and untracked files not ignored) and no path in
    /// git's index, outside validation/tensile/ and .tensile/, is a problem at the item; one that matches only paths
    /// in git's index that are not checked out (skip-worktree or missing: outside a sparse cone, or deleted) is a note
    /// on its check's report, which changes neither verdict nor exit. The directory is only read, and no store is opened.
    fn checks(&self, folder: &Path) -> Result<Vec<CheckReport>, SeamError> {
        let mut d = declared_checks(folder)?;
        let refused = receipts::read_directory(&d.top).refused;
        d.checked.problems.extend(refused.iter().map(|e| problem_from_refused(&d.top, e)));
        let not_checked_out = not_checked_out_paths(&d.top)?;
        d.checked.problems.extend(glob_problems(&d.checked.checks, &d.files, &d.paths, &not_checked_out));
        d.checked.problems.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
        let notes = glob_notes(&d.checked.checks, &d.files, &d.paths, &not_checked_out);
        let mut reports = checks_answer(&d.checked, &|p| procio::which(p).is_some())?;
        for (report, notes) in reports.iter_mut().zip(notes) {
            report.notes = notes;
        }
        Ok(reports)
    }

    fn status(&self, folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        wired_status(folder, args)
    }

    fn proven(&self, folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        wired_proven(folder, args)
    }

    #[cfg(unix)]
    fn run(&self, folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError> {
        wired_run(folder, args)
    }

    // The runners crate runs checks on unix alone.
    #[cfg(not(unix))]
    fn run(&self, _folder: &Path, _args: &RunArgs) -> Result<RunOutcome, SeamError> {
        Err(SeamError::Broke("tn runs checks on unix alone in this build".to_string()))
    }

    fn show(&self, folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        wired_show(folder, args)
    }

    #[cfg(unix)]
    fn reproduce(&self, folder: &Path, args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
        wired_reproduce(folder, args)
    }

    // The runners crate reproduces checks on unix alone.
    #[cfg(not(unix))]
    fn reproduce(&self, _folder: &Path, _args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
        Err(SeamError::Broke("tn reproduces checks on unix alone in this build".to_string()))
    }

    fn init(&self, folder: &Path) -> Result<InitOutcome, SeamError> {
        wired_init(folder)
    }
}
