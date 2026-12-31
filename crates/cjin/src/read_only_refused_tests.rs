// codechi:test zut

#[test]
fn read_only_refused() {
    use super::read_only_refused;

    let tag = cjin_store::ReadOnlyRefusal::new("save_inventory").to_string();
    for (text, expected) in [
        ("4:a write reached a store Jin opened read-only and the store refused it (save_inventory).\ntool fault: internal; slower path: the tests run by their own tool, without Jin", true),
        ("4:finding: a write reached a store Jin opened read-only and the store refused it (learn_program).\nfinding: tool fault: internal; slower path: the tests run by their own tool, without Jin\nstore not ready, nothing run: late\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", true),
        ("1:a write reached a store Jin opened read-only and the store refused it (save_inventory).\ntool fault: internal; slower path: the tests run by their own tool, without Jin\nTing not ready, nothing run: index stale", true),
        (tag.as_str(), true),
        ("4:store not ready, nothing run: late\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", false),
        ("4:git failed\ntool fault: git; slower path: g", false),
        ("", false),
        ("4:the store refused it (x).", false),
    ] {
        assert_eq!(read_only_refused(text), expected, "{text:?}");
    }
}
