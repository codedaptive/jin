//! selected_checks: the declared checks a selection names, refused whole when any takes in a left-out path, and the
//! folder read that refusal made.
//! No sibling unit test: it runs git. The integration wired_run tests (integration::wired_run_tests) prove it.
use super::asked_folder::asked_folder;
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::covered_left_out::covered_left_out;
use super::index_paths::index_paths;
use super::left_out_fix::left_out_fix;
use super::left_out_folders::left_out_folders;
use super::left_out_paths::left_out_paths;
use super::refuse_problems::refuse_problems;
use super::sparse_cone::sparse_cone;
use super::SeamError;
use crate::proof::{select_checks, selection_cover};
use ccvcslib::{git_env_removed, GitEnvPolicy};
use checks::{Check, CheckFile, Cover};
use runners::FolderRead;
use std::path::{Path, PathBuf};

/// The folder read the refusal made, handed on whole to the first selected check; None with no read.
type FirstRead = Option<FolderRead>;

/// The repository's top folder holding `folder`, the declared checks `selectors` and `level` select there, in
/// order, and the check files read. Any problem in the check files is `SeamError::Problems`. Selected checks whose
/// cover takes in (`runners::takes_in`: `checks::in_cover`, less what its `ignore` takes out unless `also` names it)
/// paths the folder's sparse patterns leave out, or whose own `jin.toml` or
/// `validation/jin/` is left out, refuse the whole selection once, naming every such path, and a folder whose paths in
/// `tracked` are all such paths once, as the folder (spec s7, s8; `refuse_left_out`). The fourth element is the folder
/// read the refusal made, Some only when that read happened; the first selected check's covered code and package
/// paths are made from it (`covered_and_key`). It only reads: no store is opened and nothing is written.
pub(super) fn selected_checks(
    folder: &Path,
    selectors: &[String],
    level: Option<&str>,
) -> Result<(PathBuf, Vec<Check>, Vec<CheckFile>, FirstRead), SeamError> {
    let d = declared_checks(folder)?;
    refuse_problems(&d.checked)?;
    let index = index_paths(&d);
    let reader = DiskReader { top: d.top.clone(), paths: d.paths.clone() };
    let cover = |c: &Check| selection_cover(c, &reader);
    let selected: Vec<Check> =
        select_checks(&d.checked.checks, selectors, level, &index, &cover).into_iter().cloned().collect();
    let first_read = refuse_left_out(&d.top, &selected, &index, &asked_folder(folder, &d.top))?;
    Ok((d.top, selected, d.files, first_read))
}

/// Refuses the run with one `SeamError::LeftOut` naming every path the folder at `top` leaves out that any of
/// `selected` takes in, with the checks taking each in (`covered_left_out`), a folder all of whose paths in `tracked`
/// (as `index_paths` gives them: git's index for the checked-out paths, then every path not checked out) are such
/// paths named once as the folder, the topmost one (`left_out_folders`), and the one fix for them all
/// (`left_out_fix`, given `tracked` to tell a file from a folder, as a cone folder's git takes folders only; `ran_in`
/// is the folder ccjin ran in, from the top; its git form depends on the folder's sparse mode, read from git's
/// effective config only when the fix is git's, `sparse_cone_at`). A stale git index in a
/// colocated jj folder can change only which folders are named whole, and so the fix line: the refused paths
/// themselves come from `left_out_paths` and `covered_left_out`, which it does not change. A path `@` does not hold
/// is a deletion, not left out, and is never refused. A package cover is resolved from every entry git sees, left-out
/// ones included (read from the commit or the index), so a left-out `Cargo.toml` still resolves it; the folder is
/// read for them only when left-out paths exist and a selected check has a package cover, and a read that fails is
/// `SeamError::Broke`. The package reader is that read's own (`runners::EntriesReader::of`: its entries and its
/// left-out paths, so it asks the folder nothing more), or one over no entries under `top` when there was no read; an
/// entry holding only its git id is read under `top`. A package that cannot be resolved adds no package paths; its
/// check still takes in its `also`, starts and pinning files.
/// With no refusal, that read is returned whole (None when there was none): nothing runs between it and the first
/// check's start but opening the store, so it is that check's own start-of-run read, and the folder is read once per
/// check rather than twice for the first.
fn refuse_left_out(top: &Path, selected: &[Check], tracked: &[String], ran_in: &str) -> Result<FirstRead, SeamError> {
    if selected.is_empty() {
        return Ok(None);
    }
    let left_out = left_out_paths(top)?;
    if left_out.is_empty() {
        return Ok(None);
    }
    let first_read =
        if selected.iter().any(|c| matches!(c.cover, Cover::Package(_))) { Some(read_once(top)?) } else { None };
    let reader = match &first_read {
        Some(read) => runners::EntriesReader::of(read),
        None => runners::EntriesReader::at(top, &[]),
    };
    let package = |c: &Check| match checks::resolve_package_cover(c, &reader) {
        Ok(paths) => Ok(Some(paths)),
        Err(e) if e.is_read_failure() => Err(e.to_string()),
        Err(_) => Ok(None),
    };
    let paths = covered_left_out(selected, &left_out, &package)
        .map_err(|e| SeamError::Broke(format!("the package a check covers cannot be read: {e}")))?;
    if paths.is_empty() {
        return Ok(first_read);
    }
    let paths = left_out_folders(paths, tracked);
    let names: Vec<String> = paths.iter().map(|(path, _)| path.clone()).collect();
    let (jj, wuji) = (top.join(".jj").is_dir(), procio::which("ccwuji").is_some());
    let cone = !jj && !wuji && sparse_cone_at(top);
    let fix = left_out_fix(&names, tracked, jj, wuji, cone, ran_in);
    Err(SeamError::LeftOut { paths, fix })
}

/// One read of the folder at `top`, every entry as git sees it, or `SeamError::Broke` when it fails.
fn read_once(top: &Path) -> Result<FolderRead, SeamError> {
    runners::read_folder(top)
        .map_err(|e| SeamError::Broke(format!("the folder's files cannot be read to resolve a package cover: {e}")))
}

/// Whether the folder at `top` is a cone-mode sparse checkout, as `sparse_cone` reads git's effective
/// `core.sparseCheckoutCone`; a git that cannot start gives false (non-cone).
fn sparse_cone_at(top: &Path) -> bool {
    let cmd = procio::Cmd {
        args: ["config", "--get", "--type=bool", "core.sparseCheckoutCone"].map(std::ffi::OsString::from).to_vec(),
        cwd: Some(top.to_path_buf()),
        env_remove: git_env_removed(GitEnvPolicy::Lifecycle, std::env::vars_os().map(|(name, _)| name)),
        ..procio::Cmd::new("git")
    };
    procio::run(&cmd).is_ok_and(|out| sparse_cone(out.code, &out.stdout))
}
