//! unknown_check_files: the check files ccjin cannot tell left out from deleted, when the folder's absent paths cannot
//! be listed (spec s9: a file it could not check is never passed).
use super::is_check_file::is_check_file;
use runners::Absence;

/// When `absent` (`runners::absent_paths`) is an error, one problem for each check file of `not_checked_out` (the
/// tracked paths missing from disk), in its order, at line 1 column 1, naming the listing's error: a file not on disk
/// could be left out, and so read from the index or `@`, or deleted, and so not read. Empty when the listing is made.
pub(crate) fn unknown_check_files(
    absent: &Result<Vec<(String, Absence)>, String>,
    not_checked_out: &[String],
) -> Vec<checks::Problem> {
    let Err(e) = absent else {
        return Vec::new();
    };
    not_checked_out
        .iter()
        .filter(|path| is_check_file(path))
        .map(|path| checks::Problem {
            file: path.clone(),
            line: 1,
            col: 1,
            what: format!(
                "ccjin could not check this check file: it is not on disk and the paths this folder leaves out \
                 cannot be listed, so it cannot be told left out from deleted: {e}"
            ),
            fix: "make the listing work (in a jj folder, where jj runs), then run again".to_string(),
        })
        .collect()
}
