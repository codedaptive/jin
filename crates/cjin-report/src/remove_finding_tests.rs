// codechi:test zut
use crate::Report;

#[test]
fn remove_finding_returns_the_line_and_keeps_every_held_ending_before_the_same_finding() {
    let held = |slots: [usize; 4]| slots.into_iter().zip(["w", "x", "y", "z"].map(String::from)).collect::<Vec<_>>();
    let mut report = Report {
        findings: vec!["a".into(), "b".into(), "c".into()],
        held_endings: held([0, 1, 2, 3]),
        ..Report::default()
    };
    assert_eq!(report.remove_finding(1), "b");
    assert_eq!(report.findings, ["a", "c"]);
    assert_eq!(report.held_endings, held([0, 1, 1, 2]));
}
