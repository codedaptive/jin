// codechi:test zut
use crate::no_progress_met::no_progress_met;
use cjin_cases::ToolFault;
use cjin_report::Report;

#[test]
fn no_progress_met_reads_the_faults_met() {
    for (label, reasons, expected) in [
        ("no fault", vec![], false),
        ("another fault", vec!["listing-timeout"], false),
        ("no-progress alone", vec!["no-progress"], true),
        ("no-progress after another fault", vec!["listing-timeout", "no-progress"], true),
    ] {
        let report = Report {
            faults: reasons.into_iter().map(|reason| ToolFault::new(reason, "a slower path")).collect(),
            ..Report::default()
        };
        assert_eq!(no_progress_met(&report), expected, "{label}");
    }
}
