// codechi:test zut
use crate::{ting_wait_line::ting_wait_line, with_store::named_with_stop};
use cjin_report::{Report, StopKind};
use cjin_runner::RunFault;
use std::collections::BTreeSet;

#[test]
fn a_stop_line_taken_for_the_store_refusal_leads_every_held_ending_and_follows_the_wait_line() {
    let wait = ting_wait_line(std::path::Path::new("/repository"), Some("indexing"));
    let mut report = Report {
        findings: vec!["earlier".into(), wait.clone(), "later".into()],
        held_endings: vec![(0, "first held".into()), (2, "after the wait".into())],
        stop_line: Some("the bound passed. cut".into()),
        stop_kind: BTreeSet::from([StopKind::Bound]),
        ..Report::default()
    };
    let ended = named_with_stop(&mut report, Ok(()), "store not ready");
    assert!(matches!(ended, Err(RunFault::Failed(text)) if text == "store not ready"));
    assert_eq!(report.exit, 4);
    assert_eq!(report.stop_line, None);
    assert_eq!(
        report.shown_findings().collect::<Vec<_>>(),
        [wait.as_str(), "the bound passed. cut", "first held", "earlier", "after the wait", "later"]
    );
}
