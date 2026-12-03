use std::collections::BTreeMap;

use serde_json::json;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{seal_receipt, CodePart, OutsideEntry, OutsideState};

#[test]
fn its_json_keys_are_the_contract_names() {
    let part = CodePart {
        before: "c0de".into(),
        after: "beef".into(),
        cover: "declared".into(),
        paths: vec!["src".into()],
        files: BTreeMap::from([("src/a".to_owned(), "d1".to_owned())]),
        commit: Some("abc".into()),
        clean: Some(false),
        sealed: true,
        outside: Vec::new(),
    };
    assert_eq!(
        serde_json::to_value(&part).unwrap(),
        json!({
            "before": "c0de", "after": "beef", "cover": "declared", "paths": ["src"],
            "files": {"src/a": "d1"}, "commit": "abc", "clean": false, "sealed": true
        })
    );
}

fn lab_entry() -> OutsideEntry {
    OutsideEntry { entry: "../lab".into(), state: OutsideState::File { digest: "d9".into() } }
}

#[test]
fn outside_entries_are_written_under_outside() {
    let part = CodePart { outside: vec![lab_entry()], ..CodePart::default() };
    let value = serde_json::to_value(&part).unwrap();
    assert_eq!(value["outside"], json!([{"entry": "../lab", "state": {"kind": "file", "digest": "d9"}}]));
}

#[test]
fn a_code_part_without_outside_reads_back_with_it_empty() {
    let words = json!({
        "before": "c0de", "after": "beef", "cover": "whole", "paths": [], "files": {},
        "commit": null, "clean": null, "sealed": false
    });
    assert_eq!(serde_json::from_value::<CodePart>(words).unwrap().outside, Vec::new());
}

#[test]
fn an_outside_entry_is_part_of_the_text_and_the_id() {
    let mut receipt = fixture_receipt();
    receipt.code.outside = vec![lab_entry()];
    let sealed = seal_receipt(receipt);
    assert_ne!(sealed.receipt.id, FIXTURE_ID);
    assert!(sealed.text.contains("\"outside\""), "{}", sealed.text);
}
