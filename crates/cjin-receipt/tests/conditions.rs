// codechi:test zut
use cjin_receipt::{HeldTest, Receipt};
use std::collections::BTreeMap;

fn held(test: &str, result: &str, outcome: &str) -> HeldTest {
    HeldTest { test: test.into(), result: result.into(), outcome: outcome.into() }
}

fn files(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect()
}

fn receipt(test: &str, child: &str) -> Result<Receipt, String> {
    Receipt::new(
        "repo".into(), "zut".into(), "h".into(), files(&[("a.rs", "1")]), files(&[("/data/x", "9")]),
        vec![held("a", "1", "pass"), held("b", "2", test)],
        vec![("x".into(), "pass".into()), ("y".into(), child.into())],
    )
}

#[test]
fn a_receipt_is_only_ever_a_pass() {
    let made = receipt("pass", "pass").unwrap();
    assert_eq!(made.children, ["x", "y"]);
    assert_eq!(made.files, files(&[("a.rs", "1")]));
    assert_eq!(made.outside, files(&[("/data/x", "9")]));
    for (test, child, named) in [("fail", "pass", "b is fail"), ("error", "pass", "b is error"), ("disputed", "pass", "b is disputed"),
        ("pass", "fail", "y, is fail")] {
        let refused = receipt(test, child).unwrap_err();
        assert!(refused.contains(named) && refused.contains("only ever a pass"), "{refused}");
    }
}

#[test]
fn receipt_id_is_canonical() {
    let mut receipt = receipt("pass", "pass").unwrap();
    let expected = receipt.id();
    for _ in 0..2 {
        for _ in 0..2 {
            assert_eq!(receipt.id(), expected);
            receipt.tests.reverse();
        }
        receipt.children.reverse();
    }
    let mut other = receipt.clone();
    other.tests[0].result = "other".into();
    assert_ne!(other.id(), expected);
    let mut other = receipt.clone();
    other.files.insert("b.rs".into(), "2".into());
    assert_ne!(other.id(), expected);
    let mut other = receipt.clone();
    other.outside.insert("/data/y".into(), "3".into());
    assert_ne!(other.id(), expected);
    let mut other = receipt;
    assert!(!other.complete);
    other.complete = true;
    assert_ne!(other.id(), expected);
}

#[test]
fn a_receipt_names_the_files_changed_since_it() {
    let receipt = Receipt::new("zone:z".into(), "zut".into(), "h".into(), files(&[("a", "1"), ("b", "2"), ("c", "3")]),
        BTreeMap::new(), vec![], vec![]).unwrap();
    assert_eq!(receipt.changed(&files(&[("a", "1"), ("b", "9"), ("d", "4")])), ["b", "c", "d"]);
    assert!(receipt.changed(&receipt.files).is_empty());
    let mut failures = Vec::new();
    for (label, before, now, expected) in [
        ("same unreadable", "unreadable:3:x", "unreadable:3:x", vec!["a"]),
        ("same readable", "1", "1", vec![]),
        ("readable to unreadable", "1", "unreadable:3:x", vec!["a"]),
        ("unreadable to readable", "unreadable:3:x", "1", vec!["a"]),
    ] {
        let receipt = Receipt::new("zone:z".into(), "zut".into(), "h".into(), files(&[("a", before)]),
            BTreeMap::new(), vec![], vec![]).unwrap();
        let actual = receipt.changed(&files(&[("a", now)]));
        if actual != expected {
            failures.push((label, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
