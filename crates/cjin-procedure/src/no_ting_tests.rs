// codechi:test zut
use crate::no_ting::no_ting;

#[test]
fn no_ting_is_a_tool_fault() {
    let error = no_ting("ccting exited 2");
    let lines: Vec<&str> = error.lines().collect();
    assert_eq!(lines, [
        "4:ccting exited 2",
        "tool fault: no-ting; slower path: the command that makes Ting answer, then the same command",
    ]);
}
