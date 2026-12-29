use super::splice_held;
use cjin_report::Report;
use std::collections::BTreeMap;

#[test]
fn held_ending_follows_the_lines_spliced_after_its_holder() {
    let mut report = Report {
        findings: vec!["holder".into(), "next".into()],
        held_endings: vec![(1, "ending".into())],
        ..Report::default()
    };
    splice_held(&mut report, BTreeMap::from([(0, vec!["unreadable a".into(), "unreadable b".into()])]));
    let shown: Vec<_> = report.shown_findings().collect();
    assert_eq!(shown, ["holder", "unreadable a", "unreadable b", "ending", "next"]);
}
