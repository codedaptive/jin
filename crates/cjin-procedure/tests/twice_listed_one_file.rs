// codechi:test zit
mod stand_ins;

use cjin_store::Receipts;
use stand_ins::{ran, Repo};

#[test]
fn twice_listed_test_runs_once_and_names_its_file() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "a/sub".into()];
    repo.cargo_roots.clear();
    repo.declared.push(("a/sub/test_x.py".into(), "zut".into()));
    repo.outcomes.insert("py:a/sub/test_x.py::test_x".into(), "pass".into());
    repo.edit("a/sub/test_x.py", "1");

    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    let listed = repo.listed.lock().unwrap();
    assert!(listed.iter().any(|root| root == "py:a"), "{listed:?}");
    assert!(listed.iter().any(|root| root == "py:a/sub"), "{listed:?}");
    assert_eq!(ran(&report), ["py:a/sub/test_x.py::test_x"], "{}", report.text());
    assert!(report.size.as_deref().is_some_and(|size| size.contains("a/sub/test_x.py (1)")), "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert_eq!(receipt.tests.iter().map(|test| test.test.as_str()).collect::<Vec<_>>(), ["py:a/sub/test_x.py::test_x"]);
    assert_eq!(receipt.files.get("a/sub/test_x.py").map(String::as_str), Some("1"));
}
