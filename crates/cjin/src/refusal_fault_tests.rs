use crate::refusal_fault::refusal_fault;
use cjin_cases::ToolFault;
use cjin_report::Report;

#[test]
fn a_refusal_ends_on_a_tool_fault_line() {
    let internal = "tool fault: internal; slower path: the tests run by their own tool, without Jin";
    let met = || vec![ToolFault::new("git", "the same command once git answers")];
    for (exit, cause, faults, after, detail) in [
        (4, Some("x"), vec![], 4, Some(format!("x\n{internal}"))),
        (1, Some("x"), vec![], 1, Some(format!("x\n{internal}"))),
        (4, Some(""), vec![], 4, Some(internal.to_string())),
        (4, Some("x\ntool fault: git; slower path: y"), vec![], 4, Some("x\ntool fault: git; slower path: y".to_string())),
        (0, None, vec![], 0, None),
        (4, Some("x"), met(), 4, Some("x".to_string())),
        (1, Some("x"), met(), 1, Some("x".to_string())),
        (4, Some(""), vec![ToolFault::test_file_missing()], 4, Some(String::new())),
    ] {
        let row = format!("{exit} {cause:?} {faults:?}");
        let mut report = Report { exit, refusal: cause.map(String::from), faults, ..Report::default() };
        refusal_fault(&mut report);
        assert_eq!((report.exit, report.refusal), (after, detail), "{row}");
    }
}
