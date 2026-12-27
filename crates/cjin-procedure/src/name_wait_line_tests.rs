// codechi:test zut
use crate::name_wait_line::name_wait_line;
use cjin_report::Report;

#[test]
fn the_wait_line_goes_right_before_the_bound_line() {
    for (label, findings, expected_findings) in [
        ("bound line in the findings", vec!["earlier", "the bound passed. cut", "0 started"],
            vec!["earlier", "wait", "the bound passed. cut", "0 started"]),
        ("no bound line, before the count line",
            vec!["earlier", "py:b listing was stopped at the bound --within gave this invocation",
                "0 test runs started, and neither a finished test nor the whole listing of a root was saved."],
            vec!["earlier", "py:b listing was stopped at the bound --within gave this invocation", "wait",
                "0 test runs started, and neither a finished test nor the whole listing of a root was saved."]),
        ("bound line as the stop line", vec!["earlier"], vec!["earlier", "wait"]),
        ("already named", vec!["wait"], vec!["wait"]),
    ] {
        let mut report = Report {
            findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        name_wait_line("wait", &mut report);
        assert_eq!(report.findings, expected_findings, "{label}");
    }
}
