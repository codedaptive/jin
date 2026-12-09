use receipts::{open_store, scrub_test_name, seal_receipt, test_list_hash, FailingTest, RunScope, Verdict};
use serde_json::json;
use tempfile::tempdir;

use crate::{git_support::init, store::publish_fixture, support::receipt};

#[test]
fn failed_test_name_survives_scrub_and_store_round_trip() {
    let dir = tempdir().unwrap();
    init(dir.path());
    let name = scrub_test_name("launchers_tests::the_table_holds_the_seven_launchers_of_spec_s10_in_order");
    let names = vec![name.clone()];
    let (sealed, _, _) = receipt(RunScope::Failed, "linux-x86_64", 100, Verdict::Failed);
    let mut r = sealed.receipt;
    r.tests.passed = 0;
    r.tests.failed = 1;
    r.tests.failures = vec![FailingTest { name, place: String::new(), message: String::new() }];
    r.tests.list = test_list_hash(&names);
    let sealed = seal_receipt(r);
    let mut store = open_store(dir.path()).unwrap();
    let (sealed, _) = publish_fixture(&mut store, &sealed, &names, RunScope::Failed, b"", &json!({})).unwrap();
    let reopened = open_store(dir.path()).unwrap();
    let read_back = reopened.receipt(&sealed.receipt.id).unwrap();
    assert_eq!(
        read_back.receipt.tests.failures[0].name,
        "launchers_tests::the_table_holds_the_seven_launchers_of_spec_s10_in_order"
    );
}
