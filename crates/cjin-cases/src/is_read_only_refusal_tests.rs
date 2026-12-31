// codechi:test zut
use crate::ToolFault;

#[test]
fn is_read_only_refusal() {
    for (text, expected) in [
        (ToolFault::read_only_refusal("save_runs"), true),
        ("4:a write reached a store Jin opened read-only and the store refused it (save_runs).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".to_owned(), true),
        (ToolFault::internal().error("git failed"), false),
        (ToolFault::store_not_ready().error("a write reached a store Jin opened read-only and the store refused it (save_runs)."), false),
        ("git failed".to_owned(), false),
    ] {
        assert_eq!(ToolFault::is_read_only_refusal(&text), expected, "{text}");
    }
}
