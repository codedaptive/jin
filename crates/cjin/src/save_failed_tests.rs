use crate::save_failed::save_failed;

#[test]
fn only_a_store_fault_after_launch_is_a_failed_save() {
    let fault = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, ccjin prune first";
    for (error, expected) in [
        (format!("4:store not ready, results not kept: the store is locked\n{fault}"), true),
        (format!("store not ready, results not kept: the store is locked\n{fault}"), true),
        (format!("4:store not ready, nothing run: the store is locked\n{fault}"), false),
        ("4:store not ready, results not kept: the store is locked\ntool fault: git; slower path: the same command once git answers".to_owned(), false),
        ("4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers".to_owned(), false),
    ] {
        assert_eq!(save_failed(&error), expected, "{error}");
    }
}
