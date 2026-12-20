use crate::named_fault::named_fault;
use cjin_cases::ToolFault;
use cjin_report::Report;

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
        (4, Some("command: git status\ntool fault: git; slower path: g"), vec![], vec![{
            let mut fault = ToolFault::new("git", "g");
            fault.commands = vec!["git status".into()];
            fault
        }]),
        (4, Some("x\ncommand: git status\npath: jin.toml\ntool fault: git; slower path: g"), vec![], vec![{
            let mut fault = ToolFault::new("git", "g");
            fault.commands = vec!["git status".into()];
            fault.paths = vec!["jin.toml".into()];
            fault
        }]),
    ] {
        let mut report = Report { exit, refusal: refusal.map(String::from), faults, ..Report::default() };
        named_fault(&mut report);
        assert_eq!(report.faults, expected, "{exit} {refusal:?}");
    }
}
