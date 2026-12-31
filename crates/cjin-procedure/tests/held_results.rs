// codechi:test zit
mod stand_ins;

use cjin_store::Receipts;
use stand_ins::Repo;

#[test]
fn spec_12_3_unreadable_held_result_the_receipt_does_not_answer() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.tests.is_empty(), "{}", first.text());
    repo.damaged = vec![(receipt.tests[0].result.clone(), "record cannot be read".into())];
    let (after, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(!after.receipts.iter().any(|line| line.contains(&receipt.id()[..12])), "{}", after.text());
    let written = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert_ne!(written.id(), receipt.id(), "{}", after.text());
    assert!(!written.tests.iter().any(|test| test.test == receipt.tests[0].test), "{}", after.text());
    assert!(!written.complete, "{}", after.text());
    assert!(after.findings.iter().any(|line| line.starts_with("zone:a zut: receipt")
        && line.contains("no longer holds") && line.contains("cannot be read")), "{}", after.text());
}
