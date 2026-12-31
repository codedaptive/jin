// codechi:test zut
use crate::{fault_and_cause, ToolFault};

#[test]
fn fault_and_cause_splits_a_fault_text() {
    let mut failures = Vec::new();
    for (text, expected) in [
        ("cause\ntool fault: git; slower path: run git", Some(("git", "run git", Some("cause")))),
        (
            "4:git failed\ntool fault: usage; slower path: cjin prove --level zut",
            Some(("usage", "cjin prove --level zut", Some("git failed"))),
        ),
        ("4:first\nsecond\ntool fault: git; slower path: run git", Some(("git", "run git", Some("first\nsecond")))),
        ("4:tool fault: git; slower path: run git", Some(("git", "run git", None))),
        ("tool fault: ; slower path: run git", None),
        ("git failed", None),
    ] {
        let expected = expected.map(|(reason, path, cause)| (ToolFault::new(reason, path), cause.map(str::to_owned)));
        let actual = fault_and_cause(text);
        if actual != expected {
            failures.push(format!("{text:?}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
