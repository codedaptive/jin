//! read_declared: read what the repository holding a folder declares, through git and the checks crate, listing the
//! check files ccjin could not check rather than refusing on them.
//!
//! No sibling unit test: it runs git. The ZITs seam::declared_checks_integration (declared_checks_tests.rs) and
//! integration::left_out_check_file_tests cover it.
use super::asked_folder::asked_folder;
use super::declared::Declared;
use super::is_check_file::is_check_file;
use super::left_out_check_files::left_out_check_files;
use super::not_checked_out_paths::not_checked_out_paths;
use super::seam_error_from_git::seam_error_from_git;
use super::tracked_paths::tracked_paths;
use super::unknown_check_files::unknown_check_files;
use super::untracked_check_files::untracked_check_files;
use super::untracked_text::untracked_text;
use super::SeamError;
use ccvcslib::{GitVcs, Vcs};
use checks::{CheckFile, Problem};
use runners::Absence;
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

/// Every check in the jin.toml files git tracks anywhere in the repository holding `folder`; an untracked check file
/// is not read. A checked-out check file is read from disk. One the folder's sparse patterns leave out
/// (`runners::absent_paths` lists it as `Absence::LeftOut`) is read as the folder holds it, from the index in a git
/// folder or from `@` in a jj one (`left_out_check_files`), so a sparse folder gives the files a full one does; the
/// files are sorted by path. A deleted one is not read. When that listing cannot be made, a tracked check file
/// missing from disk cannot be told left out from deleted: it is one of the declaration's `unchecked`
/// (`unknown_check_files`), as is a left-out one whose content cannot be read.
/// A file a check names counts as in the repository when git tracks it and it is checked out or left out, or git
/// lists it as untracked and not ignored, so a left-out `run` script still counts as its check's starts file (spec
/// s8). `not_checked_out` is the listing's paths (left out or deleted) or, when it cannot be made, the tracked paths
/// missing from the disk (`not_checked_out_paths`). The UTF-8 paths that are checked out, tracked then untracked
/// (`untracked_text`), are kept as the declaration's `paths`, with the count of tracked ones as its `tracked`.
/// `SeamError::NoCheckFile` only when no check file was read, and none has a problem or is unchecked; it names the
/// untracked check files at the top or at or under `folder` (`untracked_check_files`).
pub(crate) fn read_declared(folder: &Path) -> Result<Declared, SeamError> {
    let git = GitVcs::default();
    let top = git.working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let entries = git.tracked_entries(&top).map_err(|e| seam_error_from_git(&e))?;
    let absent = runners::absent_paths(&top);
    let not_checked_out = not_checked_out_paths(absent.clone(), &entries, &top);
    let left_out: Vec<String> = match &absent {
        Ok(paths) => paths.iter().filter(|(_, a)| *a == Absence::LeftOut).map(|(path, _)| path.clone()).collect(),
        Err(_) => Vec::new(),
    };
    let missing: HashSet<&str> = not_checked_out.iter().map(String::as_str).collect();
    let (tracked, not_text) = tracked_paths(
        entries
            .into_iter()
            .filter(|entry| entry.path.to_str().is_none_or(|path| !missing.contains(path)))
            .map(|entry| entry.path)
            .collect(),
    );
    let untracked = untracked_text(&top)?;
    let (mut files, mut problems) = read_check_files(&top, &tracked);
    let (left_files, left_problems, left_unchecked) = left_out_check_files(&top, &left_out);
    files.extend(left_files);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    problems.extend(left_problems);
    problems.extend(not_text.iter().filter(|p| is_check_file(p)).map(|p| not_utf8_path(p)));
    let mut unchecked = unknown_check_files(&absent, &not_checked_out);
    unchecked.extend(left_unchecked);
    if files.is_empty() && problems.is_empty() && unchecked.is_empty() {
        let asked = asked_folder(folder, &top);
        return Err(SeamError::NoCheckFile { untracked: untracked_check_files(&untracked, &asked), ran_in: asked });
    }
    let tracked_count = tracked.len();
    let paths: Vec<String> = tracked.into_iter().chain(untracked).collect();
    let in_repo: HashSet<&str> = paths.iter().chain(&left_out).map(String::as_str).collect();
    let mut checked = checks::read_checks(&files, &|p| in_repo.contains(p));
    checked.problems.extend(problems);
    checked.problems.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    Ok(Declared { top, checked, files, paths, tracked: tracked_count, not_checked_out, unchecked })
}

/// A tracked check file whose path is not UTF-8, named by its lossy text: ccjin cannot name it to the checks crate.
fn not_utf8_path(lossy: &str) -> Problem {
    Problem {
        file: lossy.to_string(),
        line: 1,
        col: 1,
        what: "the path is not UTF-8, so ccjin cannot read this check file".to_string(),
        fix: "rename it, or the folder holding it, to a UTF-8 name".to_string(),
    }
}

/// The text of each tracked check file under `top`, and a problem for each that cannot be read or is not UTF-8 text. A
/// file gone from the disk between the listing and the read is skipped: there is nothing of it to read.
fn read_check_files(top: &Path, tracked: &[String]) -> (Vec<CheckFile>, Vec<Problem>) {
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for path in tracked.iter().filter(|p| is_check_file(p)) {
        let text = match std::fs::read(top.join(path)) {
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => Err(e.to_string()),
            Ok(bytes) => String::from_utf8(bytes).map_err(|e| e.to_string()),
        };
        match text {
            Ok(text) => files.push(CheckFile { path: path.clone(), text }),
            Err(error) => problems.push(Problem {
                file: path.clone(),
                line: 1,
                col: 1,
                what: format!("the file cannot be read: {error}"),
                fix: "make it a readable UTF-8 file".to_string(),
            }),
        }
    }
    (files, problems)
}
