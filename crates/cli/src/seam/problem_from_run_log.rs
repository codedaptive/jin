use crate::proof::repo_relative;
use std::path::Path;

pub(crate) fn problem_from_run_log(top: &Path, problem: &receipts::RunLogProblem) -> checks::Problem {
    checks::Problem {
        file: repo_relative(top, &problem.path),
        line: problem.line,
        col: 1,
        what: if problem.line == 0 {
            "runs.log is not UTF-8 text".into()
        } else {
            format!("not a run log line: {}", problem.text)
        },
        fix: "delete the line; the next run on its platform writes it again".into(),
    }
}
