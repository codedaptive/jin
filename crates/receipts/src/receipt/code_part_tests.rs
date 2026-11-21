use std::collections::BTreeMap;

use serde_json::json;

use super::CodePart;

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
    };
    assert_eq!(
        serde_json::to_value(&part).unwrap(),
        json!({
            "before": "c0de", "after": "beef", "cover": "declared", "paths": ["src"],
            "files": {"src/a": "d1"}, "commit": "abc", "clean": false, "sealed": true
        })
    );
}
