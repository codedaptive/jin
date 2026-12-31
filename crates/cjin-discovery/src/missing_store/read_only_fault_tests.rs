use super::read_only_fault::read_only_fault;

#[test]
fn read_only_fault_by_error() {
    for (error, expected) in [
        ("store opened read-only, write refused: prune", Some("4:a write reached a store Jin opened read-only and the store refused it (prune).\ntool fault: internal; slower path: the tests run by their own tool, without Jin")),
        ("4:a write reached a store Jin opened read-only and the store refused it (save_runs).\ntool fault: internal; slower path: the tests run by their own tool, without Jin", Some("4:a write reached a store Jin opened read-only and the store refused it (save_runs).\ntool fault: internal; slower path: the tests run by their own tool, without Jin")),
        ("4:a write reached a store Jin opened read-only and the store refused it (save_runs).\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", None),
        ("4:disk full", None),
    ] {
        assert_eq!(read_only_fault(error).as_deref(), expected, "{error}");
    }
}
