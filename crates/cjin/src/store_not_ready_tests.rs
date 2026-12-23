// codechi:test zut
use super::store_not_ready;

#[test]
fn store_not_ready_names_the_reason_and_slower_path() {
    assert_eq!(store_not_ready("boom"),
        "4:boom\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
}
