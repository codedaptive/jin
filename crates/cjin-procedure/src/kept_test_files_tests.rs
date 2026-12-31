// codechi:test zut
use crate::kept_test_files::kept_test_files;
use cjin_cases::{FileRole::{ProductWithTests, TestFile}, FileRoles};
use cjin_repo::FileStates;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn a_test_role_in_any_root_counts() {
    let product = FileRoles([("a/lib.rs".into(), ProductWithTests), ("a/b/x.rs".into(), ProductWithTests)].into());
    let tests = FileRoles([("a/b/x.rs".into(), TestFile), ("a/b/y.rs".into(), TestFile)].into());
    let folder = FileRoles([("a/b/".into(), TestFile), ("a/b/mixed.swift".into(), ProductWithTests)].into());
    let states = FileStates([
        ("a/b/inside.swift".into(), "1".into()), ("a/bc/outside.swift".into(), "1".into()),
        ("a/b/mixed.swift".into(), "1".into()), ("a/b/gone.swift".into(), "-".into()),
    ].into());
    for (label, roles, expected) in [
        ("empty", BTreeMap::new(), BTreeSet::new()),
        ("product", BTreeMap::from([("rs:a".into(), product.clone())]), BTreeSet::new()),
        ("any root", BTreeMap::from([("rs:a/b".into(), tests), ("rs:a".into(), product)]),
            BTreeSet::from(["a/b/x.rs".into(), "a/b/y.rs".into()])),
        ("folder", BTreeMap::from([("sw:a".into(), folder)]),
            BTreeSet::from(["a/b/inside.swift".into(), "a/b/mixed.swift".into()])),
    ] {
        assert_eq!(kept_test_files(&roles, &states), expected, "{label}");
    }
}
