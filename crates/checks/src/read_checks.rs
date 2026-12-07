//! Reads every check file a repository has.

use crate::read_file::read_file;
use crate::{CheckFile, Checked, Problem};

/// The sound checks of `files` and every problem in them. `in_repo(p)` says whether the repository-relative path
/// `p` is a file in the repository (the caller asks git; checks runs nothing). An id used again, ignoring case, in
/// the order the files are given and then by position, is a problem naming both places, and the later check is
/// dropped; ids are compared among the checks that read without problems. Checks come in file order, then position;
/// problems sorted by file, line and column.
pub fn read_checks(files: &[CheckFile], in_repo: &dyn Fn(&str) -> bool) -> Checked {
    let mut checked = Checked::default();
    for file in files {
        let (checks, problems) = read_file(file, in_repo);
        checked.problems.extend(problems);
        for check in checks {
            // An id names its receipts folder, and a case-insensitive file system holds `Unit` and `unit` in one
            // folder. read_id admits ASCII ids only, so an ASCII case-blind comparison is exact.
            match checked.checks.iter().find(|first| first.id.eq_ignore_ascii_case(&check.id)) {
                Some(first) => checked.problems.push(Problem {
                    what: format!(
                        "the id `{}` is used twice: here and at {}:{}:{}",
                        check.id, first.file, first.line, first.col
                    ),
                    fix: "give each check its own id".to_string(),
                    file: check.file,
                    line: check.line,
                    col: check.col,
                }),
                None => checked.checks.push(check),
            }
        }
    }
    checked.problems.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    checked
}

#[cfg(test)]
#[path = "read_checks_tests.rs"]
mod read_checks_tests;
