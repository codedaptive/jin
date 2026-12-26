// codechi:test zut
use crate::fault_line::fault_line;

#[test]
fn a_fault_line_starts_with_tool_fault() {
    let mut failures = Vec::new();
    for (line, expected) in [
        ("tool fault: git; slower path: g", true),
        ("4:tool fault: x; slower path: y", false),
        ("the bound passed", false),
        ("", false),
    ] {
        if fault_line(line) != expected {
            failures.push(format!("{line:?}: expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
