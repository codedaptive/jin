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
use std::path::{Path, PathBuf};

/// The repository's top folder holding `folder`, the declared checks `selectors` and `level` select there, in
/// order, and the check files read. Any problem in the check files is `SeamError::Problems`. A selected check whose
/// `covers` or `also` take in a path the folder's sparse patterns leave out, or whose own `jin.toml` or
/// `validation/jin/` is left out, refuses the whole selection (spec s7, s8; `refuse_left_out`). It only reads: no
/// store is opened and nothing is written.
pub(super) fn selected_checks(
    folder: &Path,
    selectors: &[String],
    level: Option<&str>,
) -> Result<(PathBuf, Vec<Check>, Vec<CheckFile>), SeamError> {
    let d = declared_checks(folder)?;
    if !d.checked.problems.is_empty() {
        return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
    }
    let index = index_paths(&d)?;
    let reader = DiskReader { top: d.top.clone(), paths: d.paths.clone() };
    let cover = |c: &Check| selection_cover(c, &reader);
    let selected: Vec<Check> =
        select_checks(&d.checked.checks, selectors, level, &index, &cover).into_iter().cloned().collect();
    refuse_left_out(&d.top, &selected)?;
    Ok((d.top, selected, d.files))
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
