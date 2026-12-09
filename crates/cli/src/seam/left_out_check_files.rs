//! left_out_check_files: the check files a folder's sparse patterns leave out, read as the folder holds them.
//!
//! No sibling unit test: it runs git through `runners::read_folder`. The ZIT integration::left_out_check_file_tests
//! covers it.
use super::is_check_file::is_check_file;
use checks::{CheckFile, Problem, RepoReader};
use std::path::Path;

/// The check files among `left_out` (repository paths the folder's sparse patterns leave out, under the repository
/// top `top`), each read through one `runners::read_folder` and that read's own reader (`runners::EntriesReader::of`,
/// with the read's left-out paths, so no second lookup), so its text is what runners hashes for it: the index entry in
/// a git folder, `@` in a jj one. Returned as the files read, a problem
/// for each whose bytes are not UTF-8 text, and an unchecked problem for each that cannot be read (all of them,
/// naming the error, when the folder read fails). Nothing is read when no left-out path is a check file.
pub(crate) fn left_out_check_files(top: &Path, left_out: &[String]) -> (Vec<CheckFile>, Vec<Problem>, Vec<Problem>) {
    let wanted: Vec<&String> = left_out.iter().filter(|p| is_check_file(p)).collect();
    let mut files = Vec::new();
    let mut problems = Vec::new();
    if wanted.is_empty() {
        return (files, problems, Vec::new());
    }
    let read = match runners::read_folder(top) {
        Ok(read) => read,
        Err(e) => return (files, problems, wanted.iter().map(|path| unchecked(path, &e)).collect()),
    };
    let reader = runners::EntriesReader::of(&read);
    let mut unreadable = Vec::new();
    for path in wanted {
        match reader.read_file(path).map(String::from_utf8) {
            Ok(Ok(text)) => files.push(CheckFile { path: path.clone(), text }),
            Ok(Err(e)) => problems.push(Problem {
                file: path.clone(),
                line: 1,
                col: 1,
                what: format!("the file cannot be read: {e}"),
                fix: "make it a readable UTF-8 file".to_string(),
            }),
            Err(e) => unreadable.push(unchecked(path, &e)),
        }
    }
    (files, problems, unreadable)
}

/// A left-out check file whose content cannot be read: ccjin could not check it.
fn unchecked(path: &str, error: &str) -> Problem {
    Problem {
        file: path.to_string(),
        line: 1,
        col: 1,
        what: format!("ccjin could not check this check file: it is left out of this folder and what the folder holds for it cannot be read: {error}"),
        fix: "make the folder readable (in a jj folder, where jj runs), then run again".to_string(),
    }
}
