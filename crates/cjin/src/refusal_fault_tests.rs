use crate::refusal_fault::refusal_fault;
use cjin_report::Report;

#[test]
fn a_refusal_ends_on_a_tool_fault_line() {
    let internal = "tool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (exit, cause, after, detail) in [
        (3, Some("x"), 4, Some(format!("x\n{internal}"))),
        (4, Some("x"), 4, Some(format!("x\n{internal}"))),
        (1, Some("x"), 1, Some(format!("x\n{internal}"))),
        (4, Some(""), 4, Some(internal.to_string())),
        (4, Some("x\ntool fault: git; slower path: y"), 4, Some("x\ntool fault: git; slower path: y".to_string())),
        (0, None, 0, None),
    ] {
        let mut report = Report { exit, refusal: cause.map(String::from), ..Report::default() };
        refusal_fault(&mut report);
        assert_eq!((report.exit, report.refusal), (after, detail), "{exit} {cause:?}");
    }
}
