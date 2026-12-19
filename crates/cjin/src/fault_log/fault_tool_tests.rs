use super::fault_tool;

#[test]
fn fault_tool_rows() {
    for (reason, expected) in [("ting-not-ready", "ccting"), ("no-ting", "ccting"), ("usage", "ccjin")] {
        assert_eq!(fault_tool(reason), expected, "{reason}");
    }
}
