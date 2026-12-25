// codechi:test zut
use crate::Report;
use cjin_cases::ToolFault;

#[test]
fn tail_places_the_stop_line_by_exit() {
    let git = "tool fault: git; slower path: run git";
    let usage = "tool fault: usage; slower path: cjin prove --level zut";
    for (label, exit, stop, expected) in [
        ("exit 4 with a stop line", 4, Some("stop"), vec!["summary", "stop", usage, git]),
        ("exit 4 without a stop line", 4, None, vec!["summary", usage, git]),
        ("exit 1", 1, Some("stop"), vec![git, usage, "summary", "stop"]),
        ("exit 5", 5, Some("stop"), vec![git, usage, "summary", "stop"]),
    ] {
        let mut report = Report { exit, stop_line: stop.map(String::from), ..Report::default() };
        report.add_fault(ToolFault::new("git", "run git"));
        report.add_fault(ToolFault::new("usage", "cjin prove --level zut"));
        assert_eq!(report.tail("summary".into()), expected, "{label}");
    }
}
