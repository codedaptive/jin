use super::init_fault_cause::init_fault_cause;
use cjin_cases::ToolFault;

#[test]
fn init_fault_cause_splits_off_the_last_tool_fault_line() {
    for (text, cause, fault) in [
        (
            "/nonexistent/python3 is not installed\ntool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command",
            "/nonexistent/python3 is not installed",
            ToolFault::new("tool-missing", "/nonexistent/python3 installed, then the same command"),
        ),
        ("it broke", "it broke", ToolFault::internal()),
        (
            "line one\nline two\ntool fault: git; slower path: git run by hand\n",
            "line one\nline two",
            ToolFault::new("git", "git run by hand"),
        ),
    ] {
        assert_eq!(init_fault_cause(text), (cause, fault), "{text:?}");
    }
}
