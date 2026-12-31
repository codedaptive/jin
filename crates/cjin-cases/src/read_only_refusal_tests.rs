// codechi:test zut
use crate::ToolFault;

#[test]
fn read_only_refusal() {
    for (call, expected, cause) in [
        ("save_runs", "4:a write reached a store Jin opened read-only and the store refused it (save_runs).\ntool fault: internal; slower path: the tests run by their own tool, without Jin", "a write reached a store Jin opened read-only and the store refused it (save_runs)."),
        ("save_build_reads", "4:a write reached a store Jin opened read-only and the store refused it (save_build_reads).\ntool fault: internal; slower path: the tests run by their own tool, without Jin", "a write reached a store Jin opened read-only and the store refused it (save_build_reads)."),
    ] {
        let text = ToolFault::read_only_refusal(call);
        assert_eq!(text, expected, "{call}");
        assert_eq!(ToolFault::cause(&text).as_deref(), Some(cause), "{call}");
        assert_eq!(ToolFault::from_text(&text), Some(ToolFault::internal()), "{call}");
    }
}
