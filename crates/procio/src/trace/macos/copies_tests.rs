use super::copies::copies;
use super::report_record::ReportRecord;

#[test]
fn ignores_non_tool_events() {
    let mut unseen = Vec::new();
    let event = ReportRecord::Exec { pid: 7, program: "/w/tool".into() };
    assert!(copies(vec![(1, vec![event])], &mut unseen).is_empty());
    assert!(unseen.is_empty());
}
