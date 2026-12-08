use super::BROKEN_PHRASES;
use crate::broken::find_broken;
use crate::text::RunLog;

#[test]
fn finds_the_lines_that_mean_the_run_broke_and_no_other() {
    // (case, the line in the output, whether it is the broken reason)
    let rows = [
        ("pytest crashed", "INTERNALERROR> Traceback (most recent call last):", true),
        ("disk full", "OSError: [Errno 28] No space left on device", true),
        ("missing plugin", "pytest: error: unrecognized arguments: --cov=x", true),
        ("no pytest for -m", "/usr/bin/python3: No module named pytest", true),
        ("import failing inside a test", "E   ModuleNotFoundError: No module named 'nothere_mod'", false),
        ("an ordinary failure", "FAILED test_a.py::test_x[2-3] - assert 5 == 6", false),
    ];
    for (case, line, broken) in rows {
        let output = format!("============================= test session starts ==\n{line}\n1 failed in 0.01s\n");
        let expected = broken.then(|| line.to_string());
        assert_eq!(find_broken(RunLog::text(&output).plain_lines(), BROKEN_PHRASES, &[]), expected, "{case}");
    }
}
