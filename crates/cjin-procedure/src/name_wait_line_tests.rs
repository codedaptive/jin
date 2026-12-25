// codechi:test zut
use crate::name_wait_line::name_wait_line;
use cjin_report::Report;

#[test]
fn the_wait_line_goes_right_before_the_bound_line() {
    for (label, refusal, findings, expected_refusal, expected_findings) in [
        ("bound line in the refusal", Some("the bound passed. cut"), vec!["0 started"], Some("wait\nthe bound passed. cut"), vec!["0 started"]),
        ("bound line in the findings", None, vec!["earlier", "the bound passed. cut", "0 started"], None,
            vec!["earlier", "wait", "the bound passed. cut", "0 started"]),
        ("bound line as the stop line", None, vec!["earlier"], None, vec!["earlier", "wait"]),
        ("already named", None, vec!["wait"], None, vec!["wait"]),
    ] {
        let mut report = Report {
            refusal: refusal.map(String::from), findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        name_wait_line("wait", &mut report);
        assert_eq!(report.refusal.as_deref(), expected_refusal, "{label}");
        assert_eq!(report.findings, expected_findings, "{label}");
    }
}
