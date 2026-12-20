use crate::tool_fault::tool_fault;

#[test]
fn tags_the_cause_and_ends_with_the_reason_and_path() {
    assert_eq!(tool_fault("git", "retry", "git failed"), "4:git failed\ntool fault: git; slower path: retry");
    assert_eq!(tool_fault("git", "retry", "x\ncommand: y"), "4:x\n command: y\ntool fault: git; slower path: retry");
}
