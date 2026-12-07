//! selected_checks: the declared checks a selection names, refused whole when one takes in a left-out path.
//! No sibling unit test: it runs git. The integration wired_run tests (seam::wired_run_integration) prove it.
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::first_left_out::first_left_out;
use super::index_paths::index_paths;
use super::left_out_fix::left_out_fix;
use super::left_out_paths::left_out_paths;
use super::problem_from_checks::problem_from_checks;
use super::SeamError;
use crate::proof::{select_checks, selection_cover};
use checks::{Check, CheckFile, Cover};
use receipts::CoverEntry;
use runners::CoveredCode;
use std::path::{Path, PathBuf};

/// The first selected check's covered code from the refusal's folder read, or why its hash failed; None with no read.
type FirstRead = Option<Result<CoveredCode, String>>;

/// The repository's top folder holding `folder`, the declared checks `selectors` and `level` select there, in
/// order, and the check files read. Any problem in the check files is `SeamError::Problems`. A selected check whose
/// `covers` or `also` take in a path the folder's sparse patterns leave out, or whose own `jin.toml` or
/// `validation/jin/` is left out, refuses the whole selection (spec s7, s8; `refuse_left_out`). The fourth element is
/// the first selected check's covered code from the folder read the refusal made, or why its hash failed; it is Some
/// only when that read happened. It only reads: no store is opened and nothing is written.
pub(super) fn selected_checks(
    folder: &Path,
    selectors: &[String],
    level: Option<&str>,
) -> Result<(PathBuf, Vec<Check>, Vec<CheckFile>, FirstRead), SeamError> {
    let d = declared_checks(folder)?;
    if !d.checked.problems.is_empty() {
        return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
    }
    let index = index_paths(&d)?;
    let reader = DiskReader { top: d.top.clone(), paths: d.paths.clone() };
    let cover = |c: &Check| selection_cover(c, &reader);
    let selected: Vec<Check> =
        select_checks(&d.checked.checks, selectors, level, &index, &cover).into_iter().cloned().collect();
    let first_read = refuse_left_out(&d.top, &selected)?;
    Ok((d.top, selected, d.files, first_read))
}

/// Refuses the run with `SeamError::LeftOut` for the first of `selected` that takes in a path the folder at `top`
/// leaves out (`first_left_out`), naming the fix (`left_out_fix`). A path `@` does not hold is a deletion, not left
/// out, and is never refused. A package cover is resolved from every entry git sees, left-out ones included (read from
/// the commit or the index), so a left-out `Cargo.toml` still resolves it; the folder is read for them only when
/// left-out paths exist and a selected check has a package cover, and a read that fails is `SeamError::Broke`; an
/// entry holding only its git id is read under `top`.
/// A package that cannot be resolved takes in nothing. That read also gives the first selected check's hash, returned
/// with the entries as its covered code (or why its hash failed), and None when there was no read: nothing runs
/// between this read and that check's start but opening the store, so it is that check's own start-of-run read, and
/// the folder is read once per check rather than twice for the first.
fn refuse_left_out(top: &Path, selected: &[Check]) -> Result<FirstRead, SeamError> {
    let Some(first) = selected.first() else {
        return Ok(None);
    };
    let left_out = left_out_paths(top)?;
    if left_out.is_empty() {
        return Ok(None);
    }
    let first_read = if selected.iter().any(|c| matches!(c.cover, Cover::Package(_))) {
        Some(read_once(top, first)?)
    } else {
        None
    };
    let reader =
        runners::EntriesReader::at(top, first_read.as_ref().map_or(&[][..], |(entries, _)| entries.as_slice()));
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
        None => Ok(first_read.map(|(entries, hash)| hash.map(|hash| CoveredCode { entries, hash }))),
    }
}

/// One read of the folder at `top`: every entry, taken through a check covering no path (no `covers`, `also`,
/// `starts`, runner or results file) so the hash `covered_code_in` makes beside them hashes nothing, and `first`'s own
/// hash, or why it failed. The read is dropped on return.
fn read_once(top: &Path, first: &Check) -> Result<(Vec<CoverEntry>, Result<String, String>), SeamError> {
    let folder = runners::read_folder(top)
        .map_err(|e| SeamError::Broke(format!("the folder's files cannot be read to resolve a package cover: {e}")))?;
    let none = Check {
        cover: Cover::Paths(Vec::new()),
        starts: None,
        also: Vec::new(),
        runner: None,
        results: None,
        ..first.clone()
    };
    let entries = runners::covered_code_in(&folder, &none)
        .map_err(|e| SeamError::Broke(format!("the folder's files cannot be read to resolve a package cover: {e}")))?
        .entries;
    Ok((entries, runners::covered_hash_in(&folder, first)))
}
