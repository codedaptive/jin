use super::add_folders;
use cjin_rows::{Row, OUT};
use std::collections::BTreeMap;

#[test]
fn only_declared_ancestors_join_carried_paths() {
    let mut outside = BTreeMap::from([("data/nested/file".to_string(), "bytes".to_string())]);
    let declared = ["dat", "data", "data/nested", "data/nested/file", "data/other"]
        .map(|name| Row::new(OUT, name, "snapshot"));
    add_folders(&mut outside, declared.into());
    assert_eq!(outside, BTreeMap::from([
        ("data".into(), String::new()),
        ("data/nested".into(), String::new()),
        ("data/nested/file".into(), "bytes".into()),
    ]));
}
