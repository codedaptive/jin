//! wired_init: `tn init` through git and the checks crate: a tensile.toml proposed from the build files,
//! validation/tensile/ and the .gitattributes line for receipts.
//! No sibling unit test: it writes files and runs git. The ZIT integration::init_verb_tests covers it.
use super::declared_checks::declared_checks;
use super::disk_reader::DiskReader;
use super::problem_from_checks::problem_from_checks;
use super::proposal_problems::proposal_problems;
use super::seam_error_from_git::seam_error_from_git;
use super::tracked_paths::tracked_paths;
use super::with_receipts_line::with_receipts_line;
use super::{CheckFileOutcome, InitOutcome, SeamError};
use checks::{Proposal, Shape};
use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// Sets up the repository holding `folder` for tn. A tensile.toml at its top (any kind of entry) is kept, noting
/// whether git tracks it; else the checks crate proposes one from the files git sees, tracked or untracked and not
/// ignored, and tn writes it only when it reads cleanly beside the tracked check files and no tensile.toml has appeared
/// meanwhile. Then validation/tensile/ is made, with an empty .gitkeep, when it is missing or holds no entry, and
/// `validation/tensile/** -diff` is added to the top .gitattributes when no line equals it. Every error of the
/// proposal returns before anything is written.
pub(super) fn wired_init(folder: &Path) -> Result<InitOutcome, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let check_file = if std::fs::symlink_metadata(top.join("tensile.toml")).is_ok() {
        CheckFileOutcome::Kept { tracked: tracked(&top)?.iter().any(|path| path == "tensile.toml") }
    } else {
        propose(folder, &top)?
    };
    Ok(InitOutcome { check_file, made_folder: make_folder(&top)?, added_line: add_line(&top)? })
}

/// The UTF-8 paths, from `top`, of the files git tracks in the repository: procio's `tracked_files`, which leaves out
/// a tracked file missing from the disk and every skip-worktree entry.
fn tracked(top: &Path) -> Result<Vec<String>, SeamError> {
    let (tracked, _) =
        tracked_paths(procio::tracked_files(top, &[] as &[&str]).map_err(|e| seam_error_from_git(&e))?);
    Ok(tracked)
}

/// The proposal for `top`, checked beside the tracked check files of the repository holding `folder`, and written
/// when it reads cleanly. A path git gives that is not UTF-8 cannot be named to the checks crate, so it is not seen.
fn propose(folder: &Path, top: &Path) -> Result<CheckFileOutcome, SeamError> {
    let tracked = tracked(top)?;
    let untracked = procio::untracked_files(top).map_err(|e| seam_error_from_git(&e))?;
    let paths: Vec<String> = tracked
        .into_iter()
        .chain(untracked.into_iter().filter_map(|p| p.into_os_string().into_string().ok()))
        .collect();
    let (shapes, text) = match checks::propose_check_file(&DiskReader { top: top.to_path_buf(), paths: paths.clone() }) {
        Err(e) if e.is_read_failure() => return Err(SeamError::Broke(e.to_string())),
        Err(e) => return Err(SeamError::NoProposal(e.to_string())),
        Ok(Proposal::NoShape { why }) => return Ok(CheckFileOutcome::NoShape { why }),
        Ok(Proposal::File { shapes, text }) => (shapes, text),
    };
    let existing = match declared_checks(folder) {
        Ok(declared) => declared.files,
        Err(SeamError::NoCheckFile) => Vec::new(),
        Err(e) => return Err(e),
    };
    let in_repo: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let ids = proposal_problems(&existing, &text, &|p| in_repo.contains(p))
        .map_err(|problems| SeamError::Problems(problems.iter().map(problem_from_checks).collect()))?;
    write_proposal(top, &text, shapes, ids)
}

/// Writes `text` as a new top tensile.toml, never over one: a tensile.toml made since tn looked is kept and taken as
/// untracked, since it appeared after tn found none at the top.
fn write_proposal(top: &Path, text: &str, shapes: Vec<Shape>, ids: Vec<String>) -> Result<CheckFileOutcome, SeamError> {
    match OpenOptions::new().write(true).create_new(true).open(top.join("tensile.toml")) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(CheckFileOutcome::Kept { tracked: false }),
        Err(e) => Err(cannot("write tensile.toml", &e)),
        Ok(mut file) => {
            file.write_all(text.as_bytes()).map_err(|e| cannot("write tensile.toml", &e))?;
            Ok(CheckFileOutcome::Written { shapes, ids })
        }
    }
}

/// Makes validation/tensile/ with an empty .gitkeep when it is missing or holds no entry, so git keeps the folder;
/// whether it did.
fn make_folder(top: &Path) -> Result<bool, SeamError> {
    let dir = top.join("validation/tensile");
    if std::fs::read_dir(&dir).is_ok_and(|mut entries| entries.next().is_some()) {
        return Ok(false);
    }
    std::fs::create_dir_all(&dir).map_err(|e| cannot("make validation/tensile/", &e))?;
    std::fs::write(dir.join(".gitkeep"), "").map_err(|e| cannot("write validation/tensile/.gitkeep", &e))?;
    Ok(true)
}

/// Adds `validation/tensile/** -diff` to the top .gitattributes, made when missing, unless a line equals it; whether
/// it did.
fn add_line(top: &Path) -> Result<bool, SeamError> {
    let path = top.join(".gitattributes");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(cannot("read .gitattributes", &e)),
    };
    let Some(new) = with_receipts_line(text.as_deref()) else {
        return Ok(false);
    };
    std::fs::write(&path, new).map_err(|e| cannot("write .gitattributes", &e))?;
    Ok(true)
}

/// A broken run: tn could not do `what` on the disk, for the reason `e` gives.
fn cannot(what: &str, e: &std::io::Error) -> SeamError {
    SeamError::Broke(format!("could not {what}: {e}"))
}
