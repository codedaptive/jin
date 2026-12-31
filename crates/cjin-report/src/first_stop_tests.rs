// codechi:test zut
use crate::{ran_line_tests::row, Answer, Report, StopKind};
use std::collections::BTreeSet;

const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
const BOUND: &str = "the bound passed. cut";

#[test]
fn the_first_failure_is_the_stop_unless_a_real_stop_holds_it() {
    for (label, answered, ran, prior, expected, kind, findings, exit, named) in [
        ("stored before ran", 1, 0, None, Some("answered disputed py:t (result abc)"), vec![StopKind::Failed], vec![], 5, None),
        ("first new run", 6, 1, None, Some("ran error 0.12s py:t"), vec![StopKind::Failed], vec![], 5, None),
        ("beyond both", 6, 6, None, None, vec![], vec![], 5, None),
        ("an earlier stop keeps the line; the later failure is named by its ran row", 6, 0, Some(("build failed", StopKind::Listing)),
            Some("build failed"), vec![StopKind::Listing], vec![], 5, Some("ran fail  0.12s py:t")),
        ("an earlier stop keeps the line over a failed answer; the answer is named by its answered row", 0, 0,
            Some(("build failed", StopKind::Listing)), Some("build failed"), vec![StopKind::Listing], vec![], 5,
            Some("answered fail py:t (result abc)")),
        ("a failure after told takes the line", 6, 1, Some((TOLD, StopKind::Told)), Some("ran error 0.12s py:t"),
            vec![StopKind::Told, StopKind::Failed], vec![TOLD], 1, None),
        ("a failure after bound takes the line", 1, 0, Some((BOUND, StopKind::Bound)), Some("answered disputed py:t (result abc)"),
            vec![StopKind::Bound, StopKind::Failed], vec![BOUND], 1, None),
        ("told stays with no failure", 6, 6, Some((TOLD, StopKind::Told)), Some(TOLD), vec![StopKind::Told], vec![], 5, None),
    ] {
        let mut report = Report {
            exit: 5,
            answered: ["fail", "pass", "skipped", "disputed", "error"].map(|outcome| {
                (row(outcome).case, Answer { outcome: outcome.into(), result_id: "abc".into(), message: String::new(), reason: None })
            }).into(),
            ran: ["fail", "skipped", "pass", "error", "fail"].map(row).into(),
            stop_line: prior.map(|(line, _)| line.to_owned()),
            stop_kind: prior.map(|(_, kind)| kind).into_iter().collect(),
            ..Report::default()
        };
        report.first_stop(answered, ran);
        assert_eq!(report.stop_line.as_deref(), expected, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(kind), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<&str>>(), findings, "{label}");
        assert_eq!(report.exit, exit, "{label}");
        if let Some(named) = named {
            let text = report.text();
            let lines: Vec<&str> = text.lines().collect();
            let at = lines.iter().position(|line| *line == named);
            assert!(at.is_some_and(|at| at + 1 < lines.len()), "{label}: {named:?} before the last line in {lines:?}");
            assert_eq!(lines.last().copied(), expected, "{label}");
        }
    }
}
