// codechi:test zut
use crate::{LateFault, Report};
use cjin_cases::ToolFault;
use std::time::Instant;

#[test]
fn add_fault() {
    for (later, expected) in [
        (vec!["b.rs", "a.rs", "a.rs"], vec!["b.rs", "a.rs"]),
        (vec!["c.rs", "b.rs", "a.rs"], vec!["b.rs", "c.rs", "a.rs"]),
    ] {
        let mut report = Report::default();
        let mut first = ToolFault::new("no-runner", "first");
        first.paths.push("b.rs".into());
        let mut second = ToolFault::new("no-runner", "other");
        second.paths = later.into_iter().map(String::from).collect();
        report.add_fault(first);
        report.add_fault(second);
        assert_eq!(report.faults.len(), 1);
        assert_eq!(report.faults[0].slower_path, "first");
        assert_eq!(report.faults[0].paths, expected);
    }
    for (row, second, expected) in [
        ("new", None, vec![("git", "first")]),
        ("equal", Some(("git", "first")), vec![("git", "first")]),
        ("same reason", Some(("git", "other")), vec![("git", "first")]),
        ("distinct", Some(("build", "next")), vec![("git", "first"), ("build", "next")]),
    ] {
        let mut report = Report::default();
        report.add_fault(ToolFault::new("git", "first"));
        if let Some((reason, path)) = second {
            report.add_fault(ToolFault::new(reason, path));
        }
        let faults: Vec<_> = report.faults.iter().map(|f| (f.reason.as_str(), f.slower_path.as_str())).collect();
        assert_eq!(faults, expected, "{row}");
    }
    for (row, late, early, expected, expected_late) in [
        ("early after late, same reason", vec!["git"], "git", vec!["git"], vec![]),
        ("early after late, other reason", vec!["git"], "build", vec!["build", "git"], vec!["git"]),
        ("early replaces the second late", vec!["git", "build"], "build", vec!["build", "git"], vec!["git"]),
    ] {
        let mut report = Report::default();
        let at = Instant::now();
        for reason in late {
            report.add_late_fault(LateFault { fault: ToolFault::new(reason, "first"), met: at });
        }
        report.add_fault(ToolFault::new(early, "next"));
        let faults: Vec<_> = report.faults.iter().map(|f| f.reason.as_str()).collect();
        assert_eq!(faults, expected, "{row}");
        let late: Vec<_> = report.late_faults.iter().map(|l| l.fault.reason.as_str()).collect();
        assert_eq!(late, expected_late, "{row}");
        assert!(report.faults_outrank(), "{row}");
    }
}
