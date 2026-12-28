use super::store_write_fault;

#[test]
fn normalizes_store_write_faults() {
    let refusal = "4:a write reached a store Jin opened read-only and the store refused it (clear_tests).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (input, expected) in [
        ("store opened read-only, write refused: clear_tests", refusal),
        (refusal, refusal),
        ("disk full", "4:disk full"),
    ] {
        assert_eq!(store_write_fault(input), expected, "{input}");
    }
}
