// codechi:test zut
use crate::name_wait_line::name_wait_line;
use cjin_report::Report;

#[test]
fn the_wait_line_goes_right_before_the_bound_line() {
    const BOUND: &str = "the bound passed. cut";
    const LISTING: &str = "py:b listing was stopped at the bound --within gave this invocation";
    const COUNT: &str = "0 test runs started, and neither a finished test nor the whole listing of a root was saved.";
    for (label, findings, held, shown) in [
        ("a held bound line", vec!["earlier", "later"], vec![(1, BOUND), (2, "after")],
            vec!["earlier", "wait", BOUND, "later", "after"]),
        ("an ending told before the bound in its slot", vec!["earlier", "later"],
            vec![(1, "told ending"), (1, BOUND), (1, "0 started")],
            vec!["earlier", "told ending", "wait", BOUND, "0 started", "later"]),
        ("the last held bound", vec!["earlier"], vec![(0, "the bound passed. first"), (1, "the bound passed. last")],
            vec!["the bound passed. first", "earlier", "wait", "the bound passed. last"]),
        ("a bound line among the findings does not place it", vec![BOUND, "earlier"], vec![],
            vec![BOUND, "earlier", "wait"]),
        ("no bound line, before the count line", vec!["earlier", LISTING, COUNT], vec![(2, "told ending"), (3, "last")],
            vec!["earlier", LISTING, "told ending", "wait", COUNT, "last"]),
        ("no bound line, after a held ending", vec!["earlier"], vec![(1, "told ending")],
            vec!["earlier", "told ending", "wait"]),
        ("already named", vec!["wait"], vec![(0, BOUND)], vec![BOUND, "wait"]),
    ] {
        let mut report = Report {
            findings: findings.into_iter().map(String::from).collect(),
            held_endings: held.into_iter().map(|(at, line)| (at, line.to_string())).collect(),
            ..Report::default()
        };
        name_wait_line("wait", &mut report);
        assert_eq!(report.shown_findings().collect::<Vec<_>>(), shown, "{label}");
    }
}
