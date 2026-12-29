// codechi:test zut
use crate::Report;

#[test]
fn hold_ending_holds_a_line_after_the_findings_met_before_it_and_only_once() {
    const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
    const BOUND: &str = "the bound passed. cut";
    let mut report = Report { findings: vec!["first".into(), TOLD.into()], ..Report::default() };
    report.hold_ending(TOLD.into());
    report.findings.push("second".into());
    report.hold_ending(BOUND.into());
    report.hold_ending(TOLD.into());
    assert_eq!(report.held_endings, [(2, TOLD.to_string()), (3, BOUND.to_string())]);
    assert_eq!(report.findings, ["first", TOLD, "second"]);
}
