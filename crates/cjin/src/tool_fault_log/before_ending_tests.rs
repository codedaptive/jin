use super::before_ending;
use cjin_report::Report;

#[test]
fn inserts_once_before_the_first_ending_element() {
    const TOLD: &str = "Jin was told to stop; done";
    const BOUND: &str = "the bound passed";
    for (case, findings, held, shown) in [
        ("no ending", vec!["note"], vec![], vec!["note", "log"]),
        ("told", vec!["note", TOLD], vec![], vec!["note", "log", TOLD]),
        ("multiline", vec!["note\ncjin: usage"], vec![], vec!["log", "note\ncjin: usage"]),
        ("bound", vec!["the bound passed..."], vec![], vec!["log", "the bound passed..."]),
        ("first", vec![BOUND, "cjin: end"], vec![], vec!["log", BOUND, "cjin: end"]),
        ("present", vec!["log", "note", "cjin: end"], vec![], vec!["log", "note", "cjin: end"]),
        ("present with held", vec!["log", "note"], vec![(1, TOLD)], vec!["log", TOLD, "note"]),
        ("held stop", vec!["before", "after"], vec![(1, TOLD)], vec!["before", "log", TOLD, "after"]),
        ("held slots", vec!["a", "b"], vec![(2, BOUND), (0, TOLD)], vec!["log", TOLD, "a", "b", BOUND]),
        ("raw before held", vec!["a", "cjin: end", "b"], vec![(2, TOLD)], vec!["a", "log", "cjin: end", TOLD, "b"]),
        ("held before raw", vec!["a", "b", "cjin: end"], vec![(1, TOLD)], vec!["a", "log", TOLD, "b", "cjin: end"]),
        ("held past the end", vec!["a"], vec![(4, TOLD)], vec!["a", "log", TOLD]),
    ] {
        let mut report = Report {
            findings: findings.into_iter().map(str::to_owned).collect(),
            held_endings: held.into_iter().map(|(at, line)| (at, line.to_owned())).collect(),
            ..Report::default()
        };
        before_ending(&mut report, "log".to_owned());
        assert_eq!(report.shown_findings().collect::<Vec<_>>(), shown, "{case}");
    }
}
