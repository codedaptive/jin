use crate::named_fault::named_fault;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

#[test]
fn only_exit_four_without_a_fault_takes_the_last_fault_line_or_internal() {
    let usage = Some("jin.toml declares no zone nowhere (zones: ).\ntool fault: usage; slower path: cjin prove --level <word> --zone <one of the zones listed>");
    let internal = ToolFault::new("internal", "the tests run by their own tool, without Jin");
    for (exit, refusal, faults, expected) in [
        (4, usage, vec![], vec![ToolFault::new("usage", "cjin prove --level <word> --zone <one of the zones listed>")]),
        (4, Some("x\ntool fault: internal; slower path: the tests run by their own tool, without Jin"), vec![], vec![internal.clone()]),
        (4, Some("a refusal with no fault line"), vec![], vec![internal.clone()]),
        (4, Some("tool fault: usage; slower path: p\nx"), vec![], vec![ToolFault::new("usage", "p")]),
        (4, Some("tool fault: git; slower path: g\ntool fault: usage; slower path: p"), vec![], vec![ToolFault::new("usage", "p")]),
        (4, None, vec![], vec![internal]),
        (4, usage, vec![ToolFault::new("no-runner", "p")], vec![ToolFault::new("no-runner", "p")]),
        (1, usage, vec![], vec![]),
        (0, usage, vec![], vec![]),
        (5, usage, vec![], vec![]),
    ] {
        let mut report = Report { exit, refusal: refusal.map(String::from), faults, ..Report::default() };
        named_fault(&mut report);
        assert_eq!(report.faults, expected, "{exit} {refusal:?}");
    }
    for (row, refusal, expected) in [
        ("usage before late git", usage, vec![ToolFault::new("usage", "cjin prove --level <word> --zone <one of the zones listed>"), ToolFault::new("git", "g")]),
        ("internal before late git", Some("a refusal with no fault line"), vec![ToolFault::internal(), ToolFault::new("git", "g")]),
        ("no refusal leaves late git unchanged", None, vec![ToolFault::new("git", "g")]),
    ] {
        let mut report = Report { exit: 4, refusal: refusal.map(str::to_owned), ..Report::default() };
        report.add_late_fault(LateFault { fault: ToolFault::new("git", "g"), met: Instant::now() });
        named_fault(&mut report);
        assert_eq!(report.faults, expected, "{row}");
    }
}

#[test]
fn finished_work_with_a_late_fault_keeps_its_exit_and_last_line() {
    for (reason, slower_path, expected_line) in [
        ("git", "retry git", "tool fault: git; slower path: retry git"),
    ] {
        let mut report = Report { remaining: 0, total_unknown: false, ..Report::default() };
        report.add_late_fault(LateFault { fault: ToolFault::new(reason, slower_path), met: Instant::now() });
        report.exit = cjin_report::finish::exit_code(&report);
        assert_eq!(report.exit, 4);
        named_fault(&mut report);
        assert_eq!(report.exit, 4);
        assert_eq!(report.faults, vec![ToolFault::new("git", "retry git")]);
        assert_eq!(report.text().lines().last(), Some(expected_line));
    }
}
