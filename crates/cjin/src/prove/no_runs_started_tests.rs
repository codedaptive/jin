use super::no_runs_started::no_runs_started;

#[test]
fn reports_zero_runs_once() {
    for (detail, expected) in [
        (
            "git rev-parse: failed",
            "the bound passed before the first test could be launched; 0 test runs started. git rev-parse: failed",
        ),
        (
            "the bound passed before the first test could be launched; 0 test runs started. x",
            "the bound passed before the first test could be launched; 0 test runs started. x",
        ),
        (
            "the bound passed before the first test could be launched. x",
            "the bound passed before the first test could be launched; 0 test runs started. the bound passed before the first test could be launched. x",
        ),
    ] {
        assert_eq!(no_runs_started(detail), expected, "{detail}");
    }
}
