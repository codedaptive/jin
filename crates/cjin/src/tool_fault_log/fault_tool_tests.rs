// codechi:test zut
use super::fault_tool;

#[test]
fn only_a_fault_in_ting_names_ccting() {
    for (reason, tool) in [
        ("ting-not-ready", "ccting"),
        ("no-ting", "ccting"),
        ("usage", "ccjin"),
        ("store-not-ready", "ccjin"),
    ] {
        assert_eq!(fault_tool(reason), tool, "{reason}");
    }
}
