// codechi:test zut
use super::name_late;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

#[test]
fn bound_precedes_the_listing_fault_lines() {
    let rows: [(&str, Vec<String>, &[&str], &str); 3] = [
        ("one stop", vec!["1:Listing a: pytest could not collect a/test_a.py:\nImportError a".into()],
            &["Listing a: pytest could not collect a/test_a.py:"], "ImportError a"),
        ("two stops", vec![
            "1:Listing a: pytest could not collect a/test_a.py:\nImportError a".into(),
            "1:Listing b: pytest could not collect b/test_b.py:\nImportError b".into(),
        ], &["Listing a: pytest could not collect a/test_a.py:", "Listing b: pytest could not collect b/test_b.py:", "ImportError b"],
            "ImportError a"),
        ("single-line later stop", vec![
            "1:Listing a: pytest could not collect a/test_a.py:\nImportError a".into(),
            "1:the Swift build of the tests of b failed: bad manifest".into(),
        ], &["Listing a: pytest could not collect a/test_a.py:", "the Swift build of the tests of b failed: bad manifest"],
            "ImportError a"),
    ];
    for (name, stops, tail, stop) in rows {
        let mut report = Report::default();
        super::with_listing_stops(&stops, &mut report, |report| {
            crate::stop_ending::stop_ending(cjin_report::StopKind::Bound, "", &["b".into()], 0, 0, false, report);
        });
        let bound = report.findings.iter().position(|line| line.starts_with("the bound passed"))
            .unwrap_or_else(|| panic!("{name}: {:?}", report.findings));
        assert!(bound + tail.len() < report.findings.len(), "{name}: {:?}", report.findings);
        assert_eq!(&report.findings[report.findings.len() - tail.len()..], tail, "{name}: {:?}", report.findings);
        assert_eq!(report.stop_line.as_deref(), Some(stop), "{name}");
    }
}

#[test]
fn name_late_names_each_fault_and_cause_once_and_keeps_an_early_fault_early() {
    let git = || ToolFault::new("git", "retry");
    for (label, early, findings, causes, expected, marks, outranks) in [
        ("a late fault with its cause", None, vec![], vec!["boom"], vec!["boom"], vec!["git"], false),
        ("a cause met twice", None, vec![], vec!["boom", "boom"], vec!["boom"], vec!["git"], false),
        ("a cause already in findings", None, vec!["boom", "other"], vec!["boom"], vec!["boom", "other"], vec!["git"], false),
        ("a reason already early", Some(git()), vec![], vec!["boom"], vec!["boom"], vec![], true),
    ] {
        let mut report = Report {
            faults: early.into_iter().collect(), findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        let late = vec![LateFault { fault: git(), met: Instant::now() }];
        name_late(late, causes.into_iter().map(String::from).collect(), &mut report);
        assert_eq!(report.findings, expected, "{label}");
        assert_eq!(report.faults, [git()], "{label}");
        let late: Vec<&str> = report.late_faults.iter().map(|mark| mark.fault.reason.as_str()).collect();
        assert_eq!(late, marks, "{label}");
        assert_eq!(report.faults_outrank(), outranks, "{label}");
    }
}
