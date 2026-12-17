use crate::holders::load;
use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn load_checks_the_manifest_only_when_requested() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let state = std::env::temp_dir().join(format!("swift-holders-{}-{nonce}", std::process::id()));
    fs::create_dir(&state).unwrap();
    let dir = state.join("swift/holders");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("sample.json"), r#"{"manifest":"old","holders":{
        "r:Tests/Core/::Core.one()":["Tests/Core/A.swift"]
    }}"#).unwrap();
    let saved = BTreeMap::from([("r:Tests/Core/::Core.one()".to_owned(), vec!["Tests/Core/A.swift".to_owned()])]);
    for (root, manifest, expected) in [
        ("sample", Some("old"), saved.clone()),
        ("sample", Some("new"), BTreeMap::new()),
        ("sample", None, saved),
        ("missing", None, BTreeMap::new()),
    ] {
        assert_eq!(load(&state, root, manifest), expected, "{root} {manifest:?}");
    }
    fs::remove_dir_all(state).unwrap();
}
