// codechi:test zut
use crate::store_not_ready_nothing_run::store_not_ready_nothing_run;

#[test]
fn store_not_ready_nothing_run_names_the_bare_cause() {
    for (cause, expected) in [
        ("4:busy", "4:store not ready, nothing run: busy\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"),
        ("late", "4:store not ready, nothing run: late\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"),
        ("4:store unusable for this call: a prune is running", "4:store not ready, nothing run: a prune is running\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"),
    ] {
        assert_eq!(store_not_ready_nothing_run(cause), expected, "{cause}");
    }
}
