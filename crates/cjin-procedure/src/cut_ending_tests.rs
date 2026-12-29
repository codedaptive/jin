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
        let shown: Vec<_> = report.shown_findings().map(String::as_str).collect();
        let bound = shown.iter().position(|line| line.starts_with("the bound passed"))
            .unwrap_or_else(|| panic!("{name}: {shown:?}"));
        assert!(bound + tail.len() < shown.len(), "{name}: {shown:?}");
        assert!(shown.ends_with(tail), "{name}: {shown:?}");
        assert_eq!(report.stop_line.as_deref(), Some(stop), "{name}");
    }
}

#[test]
fn listing_failure_with_later_told_completes_both_endings() {
    let mut report = Report { exit: 1, ..Report::default() };
    let stops = vec!["1:Listing a: pytest could not collect a/test_a.py:\nImportError a".into()];
    super::with_listing_stops(&stops, &mut report, |report| {
        crate::stop_ending::stop_ending(cjin_report::StopKind::Bound, "", &["b".into()], 0, 0, false, report);
        report.add_finding("later interrupt".into());
        crate::later_stop::later_stop(report, cjin_report::StopKind::Told, cjin_report::told_stop_line(0));
    });
    report.complete_ending(Some(false));

    let bound = "the bound passed before the first test could be launched; roots not listed: b; 0 test runs started. What finished is not kept.";
    let told = "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is not kept.";
    let listing = "Listing a: pytest could not collect a/test_a.py:";
    let text = report.text();
    let json = report.json();
    for output in [&text, &json] {
        assert_eq!(output.matches(bound).count(), 1, "{output}");
        assert_eq!(output.matches(told).count(), 1, "{output}");
        assert_eq!(output.matches("What finished is not kept.").count(), 2, "{output}");
        let positions: Vec<usize> = [bound, "later interrupt", told, listing].iter()
            .map(|part| output.find(part).unwrap_or_else(|| panic!("missing {part}: {output}"))).collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{output}");
    }
    assert!(text.find(listing) < text.find("ImportError a"), "{text}");
    assert!(json.contains("\"stop_line\":\"ImportError a\""), "{json}");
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
