// codechi:test zut
use crate::ting_not_ready::ting_not_ready;
use std::path::Path;

#[test]
fn ting_not_ready_is_a_tool_fault() {
    let error = ting_not_ready(Path::new("/repo"), "stale: a.py");
    let lines: Vec<&str> = error.lines().collect();
    assert_eq!(lines, [
        "4:Ting's answer cannot be used (stale: a.py).",
        "tool fault: ting-not-ready; slower path: ccting sync /repo, then the same command",
    ]);
}
