// codechi:test zut
use crate::Report;
use cjin_cases::ToolFault;

#[test]
fn ending_faults() {
    for (row, exit, faults, expected_ending, expected_others) in [
        ("exit 0", 0, vec!["git", "build"], Some("git"), vec!["build"]),
        ("exit 1", 1, vec!["git", "build"], None, vec!["git", "build"]),
        ("exit 4", 4, vec!["git", "build"], Some("git"), vec!["build"]),
        ("exit 5", 5, vec!["git", "build"], None, vec!["git", "build"]),
        ("exit 4, no faults", 4, vec![], None, vec![]),
    ] {
        let faults = faults.into_iter().map(|reason| ToolFault::new(reason, "run it")).collect();
        let report = Report { exit, faults, ..Report::default() };
        let (ending, others) = report.ending_faults();
        assert_eq!(ending.map(|fault| fault.reason.as_str()), expected_ending, "{row}");
        let others: Vec<_> = others.iter().map(|fault| fault.reason.as_str()).collect();
        assert_eq!(others, expected_others, "{row}");
    }
}
