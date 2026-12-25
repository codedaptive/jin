// codechi:test zut
use crate::no_progress_met::no_progress_met;
use cjin_cases::ToolFault;
use cjin_report::Report;

#[test]
fn no_progress_met_reads_the_faults_met() {
    for (label, reasons, refusal, expected) in [
        ("no fault", vec![], None, false),
        ("another fault", vec!["listing-timeout"], None, false),
        ("named only in the refusal", vec![], Some("tool fault: no-progress; slower path: a longer --within, or none"), false),
        ("no-progress alone", vec!["no-progress"], None, true),
        ("no-progress after another fault", vec!["listing-timeout", "no-progress"], None, true),
    ] {
        let report = Report {
            faults: reasons.into_iter().map(|reason| ToolFault::new(reason, "a slower path")).collect(),
            refusal: refusal.map(String::from), ..Report::default()
        };
        assert_eq!(no_progress_met(&report), expected, "{label}");
    }
}
