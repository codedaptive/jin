use crate::Report;
use cjin_cases::ToolFault;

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
    let status = "git status --porcelain";
    let head = "git rev-parse HEAD";
    for (row, commands) in [
        ("two git commands", vec![status, head]),
        ("repeat first", vec![status, head, status]),
    ] {
        let mut report = Report::default();
        for command in commands {
            let mut fault = ToolFault::new("git", "the same command once git answers");
            fault.commands.push(command.into());
            report.add_fault(fault);
        }
        assert_eq!(report.faults.len(), 1, "{row}");
        assert_eq!(report.faults[0].slower_path, "the same command once git answers", "{row}");
        assert_eq!(report.faults[0].commands, [status, head], "{row}");
    }
}
