use std::collections::BTreeSet;

use serde_json::json;

use crate::directory::test_receipt;
use crate::receipt::{Reach, Receipt, Verdict};

use super::named_lists;

fn plain(list: &str, earlier: Option<&str>) -> Receipt {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    let mut receipt = sealed.receipt;
    receipt.tests.list = list.into();
    receipt.tests.earlier_list = earlier.map(Into::into);
    receipt
}

fn reach_on(base: serde_json::Value) -> Receipt {
    let mut receipt = plain("aaaa", None);
    receipt.reach = Some(Reach {
        base: "base-commit".into(),
        tests: vec!["t::a".into()],
        base_receipt: base,
        completeness: Vec::new(),
    });
    receipt
}

#[test]
fn named_lists_follows_list_earlier_list_and_carried_base() {
    let base_with_list = serde_json::to_value(plain("ba51", None)).unwrap();
    let base_with_earlier = serde_json::to_value(plain("ba52", Some("e4b2"))).unwrap();
    let rows: [(&str, Vec<Receipt>, &[&str]); 5] = [
        ("plain", vec![plain("aaaa", None)], &["tests-aaaa.txt"]),
        ("earlier", vec![plain("aaaa", Some("e4a1"))], &["tests-aaaa.txt", "tests-e4a1.txt"]),
        ("reach base with list", vec![reach_on(base_with_list)], &["tests-aaaa.txt", "tests-ba51.txt"]),
        (
            "reach base with earlier",
            vec![reach_on(base_with_earlier)],
            &["tests-aaaa.txt", "tests-ba52.txt", "tests-e4b2.txt"],
        ),
        ("base that does not parse", vec![reach_on(json!({"not": "a receipt"}))], &["tests-aaaa.txt"]),
    ];
    let mut failures = Vec::new();
    for (name, receipts, expected) in rows {
        let expected: BTreeSet<String> = expected.iter().map(|name| (*name).to_owned()).collect();
        let got = named_lists(&receipts);
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
