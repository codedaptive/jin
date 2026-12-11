use std::fs;

use tempfile::TempDir;

use super::{run_log_problems, RunLogProblem};

const GOOD: &str = "2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef";
const BAD: &str = "2024-02-29T12:34:56Z macos-aarch64 not-available tests=uncounted wall=- cpu=- code=aaaabbbbccccdddd commit=- ccjin=0.5.8 receipt=0123456789abcdef";

#[test]
fn a_bad_runs_log_line_is_reported_with_its_line_number() {
    let root = TempDir::new().unwrap();
    let unit = root.path().join("validation/jin/unit");
    let lint = root.path().join("validation/jin/lint");
    fs::create_dir_all(&unit).unwrap();
    fs::create_dir_all(&lint).unwrap();
    fs::write(unit.join("runs.log"), format!("{GOOD}\n{BAD}\n")).unwrap();
    fs::write(lint.join("receipt.json"), "{}").unwrap();
    assert_eq!(
        run_log_problems(root.path()),
        vec![RunLogProblem { path: unit.join("runs.log"), line: 2, text: BAD.to_owned() }]
    );
}
