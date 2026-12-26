// codechi:test zut
use crate::{LateFault, Report};
use cjin_cases::ToolFault;
use std::time::{Duration, Instant};

fn git(path: &str) -> ToolFault {
    ToolFault { paths: vec![path.into()], ..ToolFault::new("git", "run git") }
}

#[test]
fn add_late_fault() {
    let at = Instant::now();
    for (row, early, late, expected_paths, expected_late) in [
        ("new reason", None, vec![("a.rs", 5)], vec!["a.rs"], vec![("git", 5)]),
        ("reason already early", Some("a.rs"), vec![("b.rs", 5)], vec!["a.rs", "b.rs"], vec![]),
        ("same late reason, earlier", None, vec![("a.rs", 5), ("b.rs", 2)], vec!["a.rs", "b.rs"], vec![("git", 2)]),
        ("same late reason, later", None, vec![("a.rs", 5), ("b.rs", 8)], vec!["a.rs", "b.rs"], vec![("git", 5)]),
    ] {
        let mut report = Report::default();
        if let Some(path) = early {
            report.add_fault(git(path));
        }
        for (path, ms) in late {
            report.add_late_fault(LateFault { fault: git(path), met: at + Duration::from_millis(ms) });
        }
        assert_eq!(report.faults.len(), 1, "{row}");
        assert_eq!(report.faults[0].reason, "git", "{row}");
        assert_eq!(report.faults[0].paths, expected_paths, "{row}");
        let late: Vec<_> = report.late_faults.iter().map(|l| (l.fault.reason.as_str(), l.met.duration_since(at).as_millis())).collect();
        assert_eq!(late, expected_late, "{row}");
    }
}
