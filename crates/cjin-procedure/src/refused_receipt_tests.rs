// codechi:test zut
use crate::refused_receipt::refused_receipt;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

const DISPUTED: &str = "py:t is disputed: a run of the same code did not pass.";
const DISPUTE_LINE: &str = "zone:a zut: the store refused its receipt: py:t is disputed: a run of the same code did not pass.";
const UNKEPT_LINE: &str = "zone:a zut: the store refused its receipt: py:t no longer holds.";
const OTHER_LINE: &str = "zone:a zut: the store refused its receipt: database unavailable";
const INTERNAL: &str = "tool fault: internal; slower path: the tests run by their own tool, without Jin";

#[test]
fn a_refused_receipt_is_a_stop_a_finding_or_a_fault_by_its_reason() {
    for (label, prior, why, line, kind, findings, disputed, unkept, faults) in [
        ("a dispute is the stop", None, DISPUTED, Some(DISPUTE_LINE), Some(StopKind::Disputed), vec![], true, None, vec![]),
        ("a dispute after an earlier real stop is a finding", Some(("ran fail t", StopKind::Failed)), DISPUTED,
            Some("ran fail t"), Some(StopKind::Failed), vec![DISPUTE_LINE], true, None, vec![]),
        ("a receipt that no longer holds is a finding", None, "py:t no longer holds.", None, None, vec![UNKEPT_LINE],
            false, Some(UNKEPT_LINE), vec![]),
        ("another reason adds its fault", None, "database unavailable", None, None, vec![OTHER_LINE], false, None,
            vec![INTERNAL]),
    ] {
        let mut report = Report {
            stop_line: prior.map(|(line, _)| line.to_string()), stop_kind: prior.map(|(_, kind)| kind).into_iter().collect(), ..Report::default()
        };
        refused_receipt(&mut report, "zone:a", "zut", why);
        assert_eq!(report.stop_line.as_deref(), line, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(kind), "{label}");
        assert_eq!(report.findings, findings, "{label}");
        assert_eq!(report.disputed_receipt, disputed, "{label}");
        assert_eq!(report.unkept_line.as_deref(), unkept, "{label}");
        let fault_lines: Vec<String> = report.faults.iter().map(cjin_cases::ToolFault::line).collect();
        assert_eq!(fault_lines, faults, "{label}");
    }
}

#[test]
fn a_second_receipt_that_no_longer_holds_keeps_the_first_as_the_ending() {
    let mut report = Report::default();
    refused_receipt(&mut report, "zone:a", "zut", "py:t no longer holds.");
    refused_receipt(&mut report, "zone:b", "zut", "py:u no longer holds.");
    assert_eq!(
        report.unkept_line.as_deref(),
        Some("zone:a zut: the store refused its receipt: py:t no longer holds.")
    );
    assert_eq!(
        report.findings,
        [
            "zone:a zut: the store refused its receipt: py:t no longer holds.",
            "zone:b zut: the store refused its receipt: py:u no longer holds.",
        ]
    );
}
