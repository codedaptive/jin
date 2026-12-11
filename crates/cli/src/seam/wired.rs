//! Wired: the seam of this build. Every Wired verb (checks, status, proven, run, show, reproduce, init, learn, clean)
//! first refuses a folder in a jj workspace that is not colocated as not a
//! git repository (spec s8). It answers `checks` from the tracked check files, the paths git lists and the
//! paths in git's index that are not checked out (for cover globs that match no file, or only files not checked out)
//! and the files refused as receipts under validation/jin/ (a receipt file it cannot read, or a check file it could
//! not check, is a problem it could not check, exit 5, or not available jj, exit 3, when a check file could not be
//! checked in a jj folder whose jj is missing and no receipt file cannot be read; another problem's 2 comes first),
//! `status` from the receipts the store knows of (a check whose folder holds a file that is not a receipt, or that
//! stands on a receipt file it cannot read, is unproven, exit 6; under `--here`, with this machine's tool versions
//! asked likewise), `proven` at any commit
//! from that commit alone (under `--here`, with this machine's tool versions asked from the working folder), both
//! counting only receipts validly signed by the build that made them, `run` by running each check through the
//! runners crate and keeping its receipt through the receipts crate, where no receipt answers (and refusing, with the
//! fix, a check that covers a path the folder left out, and a check whose folder holds a file that is not a receipt,
//! exit 2, the other checks run as usual), `show` from validation/jin/ or the store, by
//! receipt id or by check (the receipt standing for its code now), with its test names when asked, `reproduce` by
//! running a check again at a commit in a clean checkout and keeping the receipt that says what it repeated,
//! `init` by proposing a jin.toml from the build files when none is at the top, with a learning run of each
//! proposed check before writing it (spec s4) unless `--no-learn`, making validation/jin/ and putting the
//! .gitattributes line `validation/jin/** -diff merge=binary` in place of `validation/jin/** -diff` or adding it,
//! `learn` by running each selected check under the runners
//! crate's tracer (once, and on macOS a cargo build once more), writing no receipt, and `clean` by sweeping the
//! store's old logs and moved results files through the receipts crate, keeping every receipt.
use super::checks_answer::checks_answer;
use super::read_declared::read_declared;
use super::glob_notes::glob_notes;
use super::glob_problems::glob_problems;
use super::jj_missing::jj_missing;
use super::non_colocated_jj::non_colocated_jj;
use super::problem_from_checks::problem_from_checks;
use super::wired_clean::wired_clean;
use super::wired_init::wired_init;
use super::wired_learn::wired_learn;
use super::wired_proven::wired_proven;
use super::wired_reproduce::wired_reproduce;
use super::wired_run::wired_run;
use super::wired_show::wired_show;
use super::wired_status::wired_status;
use super::{InitOutcome, LearnOutcome, Proving, RunOutcome, SeamError, Shown};
use crate::args::{InitArgs, LearnArgs, ProvenArgs, ReproduceArgs, RunArgs, ShowArgs, StatusArgs};
use crate::proof::problem_from_refused;
use crate::report::{CheckReport, ReproduceReport};
use receipts::ReceiptFileError;
use std::cell::OnceCell;
use std::path::Path;

/// The seam `ccjin` runs with.
pub struct Wired;

impl Proving for Wired {
    /// Every check in the jin.toml files git tracks anywhere in the repository holding `folder` (`read_declared`: a
    /// left-out one read as the folder holds it, a deleted or untracked one not read). A file a check names counts as
    /// in the repository when git tracks it and it is checked out or left out, or git lists it as untracked and not
    /// ignored. Each .json file under validation/jin/ that is not a receipt, whatever folder holds it, is a problem
    /// naming that file (spec s7): only `checks` refuses every such file. Each check file ccjin could not check (the
    /// declaration's `unchecked`) and each receipt file that cannot be read is a problem too, listed after the others,
    /// so the first problem's fix stays the next step (exit 2); when those are the only problems, the answer is
    /// `SeamError::NotAvailable` jj (exit 3) when some check file could not be checked, the top is a jj folder whose jj
    /// is missing (`jj_missing`) and no receipt file
    /// cannot be read (spec s9: 5 comes before 3), else `SeamError::Unreadable` (could not finish, exit 5). Each glob
    /// item of a check's `covers` that matches no path git lists there (tracked files that are checked out, and
    /// untracked files not ignored) and no path in git's index, outside validation/jin/ and .jin/, is a problem at the
    /// item; one that matches only paths in git's index that are not checked out (`not_checked_out_paths` lists them:
    /// left out by the sparse patterns, or deleted) is a note on its check's report, which changes neither verdict nor
    /// exit. The directory is only read, and no store is opened.
    /// A folder in a jj workspace that is not colocated is refused first, as not a git repository.
    fn checks(&self, folder: &Path) -> Result<Vec<CheckReport>, SeamError> {
        readable(folder)?;
        let mut d = read_declared(folder)?;
        let (unreadable, refused): (Vec<_>, Vec<_>) = receipts::read_directory_heads(&d.top)
            .refused
            .into_iter()
            .partition(|e| matches!(e, ReceiptFileError::Io { .. }));
        d.checked.problems.extend(refused.iter().map(|e| problem_from_refused(&d.top, e)));
        let places: Vec<OnceCell<_>> = d.checked.checks.iter().map(|_| OnceCell::new()).collect();
        let check_index = checks::CheckIndex::new(&d.files);
        d.checked.problems.extend(glob_problems(
            &d.checked.checks,
            &places,
            &check_index,
            &d.paths,
            &d.not_checked_out,
        ));
        d.checked.problems.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
        let unchecked = std::mem::take(&mut d.unchecked);
        let jj_stops = !unchecked.is_empty() && unreadable.is_empty() && jj_missing(&d.top);
        let unreadable: Vec<_> =
            unchecked.into_iter().chain(unreadable.iter().map(|e| problem_from_refused(&d.top, e))).collect();
        if d.checked.problems.is_empty() && !unreadable.is_empty() {
            if jj_stops {
                return Err(SeamError::NotAvailable { tool: "jj".into() });
            }
            return Err(SeamError::Unreadable(unreadable.iter().map(problem_from_checks).collect()));
        }
        d.checked.problems.extend(unreadable);
        let notes = glob_notes(&d.checked.checks, &places, &check_index, &d.paths, &d.not_checked_out);
        let mut reports = checks_answer(&d.checked, &|p| procio::which(p).is_some())?;
        for (report, notes) in reports.iter_mut().zip(notes) {
            report.notes = notes;
        }
        Ok(reports)
    }

    fn status(&self, folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        readable(folder)?;
        wired_status(folder, args)
    }

    fn proven(&self, folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        readable(folder)?;
        wired_proven(folder, args)
    }

    fn run(&self, folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError> {
        readable(folder)?;
        wired_run(folder, args)
    }

    fn show(&self, folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        readable(folder)?;
        wired_show(folder, args)
    }

    fn reproduce(&self, folder: &Path, args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
        readable(folder)?;
        wired_reproduce(folder, args)
    }

    fn init_with(&self, folder: &Path, args: &InitArgs) -> Result<InitOutcome, SeamError> {
        readable(folder)?;
        wired_init(folder, !args.no_learn)
    }

    fn learn(&self, folder: &Path, args: &LearnArgs) -> Result<Vec<LearnOutcome>, SeamError> {
        readable(folder)?;
        wired_learn(folder, args)
    }

    fn clean(&self, folder: &Path, max_age_ms: u64) -> Result<receipts::Swept, SeamError> {
        readable(folder)?;
        wired_clean(folder, max_age_ms)
    }
}

/// Refuses `folder` when it is in a jj workspace that is not colocated. Its full path is walked, so a relative folder
/// still sees the folders above it; a folder that cannot be resolved is walked as given, and git gives its own answer.
fn readable(folder: &Path) -> Result<(), SeamError> {
    let full = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    non_colocated_jj(&full, &|p| p.exists())
}
