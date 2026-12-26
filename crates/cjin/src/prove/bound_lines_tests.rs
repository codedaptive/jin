// codechi:test zut
use super::bound_lines::bound_lines;

#[test]
fn bound_lines_parts_fault_lines_from_said_lines() {
    let mut failures = Vec::new();
    for (row, text, expected) in [
        ("numeric tag dropped", "5:the bound passed\ntool fault: git; slower path: g",
            (vec!["tool fault: git; slower path: g"], vec!["the bound passed"])),
        ("other tag kept", "py:t was stopped", (vec![], vec!["py:t was stopped"])),
        ("plain line", "the bound passed", (vec![], vec!["the bound passed"])),
        ("fault between said lines", "first said\ntool fault: git; slower path: g\nsecond said",
            (vec!["tool fault: git; slower path: g"], vec!["first said", "second said"])),
    ] {
        let parted = bound_lines(text);
        if parted != expected {
            failures.push(format!("{row}: {parted:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
