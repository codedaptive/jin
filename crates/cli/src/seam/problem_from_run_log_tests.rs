use super::problem_from_run_log::problem_from_run_log;
use std::path::Path;

#[test]
fn maps_line_and_file_problems_to_repository_locations() {
    let top = Path::new("/repo");
    for (line, text, what) in [(3, "bad data", "not a run log line: bad data"), (0, "", "runs.log is not UTF-8 text")] {
        let problem = receipts::RunLogProblem {
            path: top.join("validation/jin/example/runs.log"),
            line,
            text: text.into(),
        };
        let expected = checks::Problem {
            file: "validation/jin/example/runs.log".into(),
            line,
            col: 1,
            what: what.into(),
            fix: "delete the line; the next run on its platform writes it again".into(),
        };
        assert_eq!(problem_from_run_log(top, &problem), expected, "line {line}");
    }
}
