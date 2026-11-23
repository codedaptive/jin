//! declared_checks: read what the repository holding a folder declares, through git and the checks crate.
use super::declared::Declared;
use super::is_check_file::is_check_file;
use super::seam_error_from_git::seam_error_from_git;
use super::tracked_paths::tracked_paths;
use super::SeamError;
use checks::{CheckFile, Problem};
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

/// Every check in the tensile.toml files git tracks anywhere in the repository holding `folder`; an untracked
/// check file is not read. A file a check names counts as in the repository when git tracks it or lists it as
/// untracked and not ignored. The tracked files are procio's `tracked_files`, which leaves out a tracked file missing
/// from the disk and every skip-worktree entry, so a skip-worktree tensile.toml is not read. The UTF-8 paths of both
/// kinds, tracked then untracked, are kept as the declaration's `paths`.
pub(crate) fn declared_checks(folder: &Path) -> Result<Declared, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let (tracked, not_text) =
        tracked_paths(procio::tracked_files(&top, &[] as &[&str]).map_err(|e| seam_error_from_git(&e))?);
    let untracked: Vec<String> = procio::untracked_files(&top)
        .map_err(|e| seam_error_from_git(&e))?
        .into_iter()
        .filter_map(|p| p.into_os_string().into_string().ok())
        .collect();
    let (files, mut problems) = read_check_files(&top, &tracked);
    problems.extend(not_text.iter().filter(|p| is_check_file(p)).map(|p| not_utf8_path(p)));
    if files.is_empty() && problems.is_empty() {
        return Err(SeamError::NoCheckFile);
    }
    let paths: Vec<String> = tracked.into_iter().chain(untracked).collect();
    let in_repo: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let mut checked = checks::read_checks(&files, &|p| in_repo.contains(p));
    checked.problems.extend(problems);
    checked.problems.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    Ok(Declared { top, checked, files, paths })
}

/// A tracked check file whose path is not UTF-8, named by its lossy text: tn cannot name it to the checks crate.
fn not_utf8_path(lossy: &str) -> Problem {
    Problem {
        file: lossy.to_string(),
        line: 1,
        col: 1,
        what: "the path is not UTF-8, so tn cannot read this check file".to_string(),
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
