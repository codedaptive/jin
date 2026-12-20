// codechi:test zut
use crate::partial_changed::partial_changed;
use cjin_repo::FileStates;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn receipt_changes_and_node_base_changes_without_declaration_edits() {
    let base = FileStates(["a/edit", "a/gone", "a/line", "a/back", "a/same", "b/gone"]
        .map(|file| (file.into(), "1".into())).into());
    let now = BTreeMap::from([
        ("a/edit".into(), "2".into()), ("a/new".into(), "1".into()),
        ("a/line".into(), "2".into()), ("a/back".into(), "1".into()), ("a/same".into(), "1".into()),
    ]);
    let declarations = BTreeMap::from([("a/line".into(), false)]);
    let files = partial_changed(vec!["a/back".into(), "a/edit".into()], &now, &base, &declarations, |f| f.starts_with("a/"));
    assert_eq!(files, BTreeSet::from(["a/back", "a/edit", "a/gone", "a/new"].map(String::from)));
}
