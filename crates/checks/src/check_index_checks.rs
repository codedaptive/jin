//! The checks of every file in a check index.

use crate::read_file::read_file;
use crate::{CheckIndex, Checked, Problem};

impl CheckIndex<'_> {
    /// The sound checks of the index's files and every problem in them, by the rules `read_checks` states.
    pub fn checks(&self, in_repo: &dyn Fn(&str) -> bool) -> Checked {
        let mut checked = Checked::default();
        for (i, file) in self.files.iter().enumerate() {
            let (checks, problems) = read_file(file, self.parsed(i), in_repo);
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
}

#[cfg(test)]
#[path = "check_index_checks_tests.rs"]
mod check_index_checks_tests;
