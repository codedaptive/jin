//! Reads every check file a repository has.

use crate::{CheckFile, CheckIndex, Checked};

/// The sound checks of `files` and every problem in them. `in_repo(p)` says whether the repository-relative path
/// `p` is a file in the repository (the caller asks git; checks runs nothing). An id used again, ignoring case, in
/// the order the files are given and then by position, is a problem naming both places, and the later check is
/// dropped; ids are compared among the checks that read without problems. Checks come in file order, then position;
/// problems sorted by file, line and column. The one-shot form of `CheckIndex::checks`: it parses each
/// file once.
pub fn read_checks(files: &[CheckFile], in_repo: &dyn Fn(&str) -> bool) -> Checked {
    CheckIndex::new(files).checks(in_repo)
}

#[cfg(test)]
#[path = "read_checks_tests.rs"]
mod read_checks_tests;
