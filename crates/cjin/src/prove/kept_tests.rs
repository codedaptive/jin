// codechi:test zut
use super::kept;
use cjin_report::Report;

#[test]
fn kept_requires_no_cause_and_no_failed_save() {
    let failed = "store not ready, results not kept: r";
    for (finding, cause, expected) in [
        ("other finding", None, true),
        (failed, None, false),
        ("other finding", Some("store not ready, nothing run: r"), false),
        ("other finding", Some(failed), false),
    ] {
        let mut report = Report::default();
        report.findings.push(finding.into());
        assert_eq!(kept(&report, cause), expected, "{finding}, {cause:?}");
    }
}
