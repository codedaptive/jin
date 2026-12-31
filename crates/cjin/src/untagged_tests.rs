// codechi:test zut
use super::untagged;

#[test]
fn untagged_strips_only_a_leading_tool_fault_tag() {
    for (text, expected) in [
        ("4:store not ready\ntool fault: x; slower path: y", "store not ready\ntool fault: x; slower path: y"),
        ("plain", "plain"),
        ("1:a test failed", "1:a test failed"),
        ("finding: 4:kept", "finding: 4:kept"),
        ("4:4:twice", "4:twice"),
    ] {
        assert_eq!(untagged(text), expected, "{text}");
    }
}
