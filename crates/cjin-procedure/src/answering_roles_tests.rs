// codechi:test zut
use crate::answering_roles::answering_roles;
use crate::declaration_free_code_tests::Blobs;
use cjin_cases::{FileRole, FileRoles, RunnerConfig};
use cjin_repo::FileStates;
use cjin_store::{History, LISTING_NOTE_KIND};
use std::collections::BTreeMap;
use std::path::Path;
use store_memory::Memory;

#[test]
fn only_configured_roots_with_current_roles_answer() {
    let runners = [RunnerConfig {
        name: "rs".into(), kind: "cargo".into(), roots: vec!["".into(), "b".into()], program: None,
    }];
    let code = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let field = r#"{"b/src/lib.rs":"ProductWithTests"}"#;
    let roles = FileRoles([("b/src/lib.rs".into(), FileRole::ProductWithTests)].into());
    for (source, fields, expected) in [
        ("rs:b", format!("{code}\t\t{field}\t{code}"), BTreeMap::from([("rs:b".into(), roles.clone())])),
        ("rs:.", format!("{code}\t\t{field}\t{code}"), BTreeMap::from([("rs:.".into(), roles)])),
        ("rs:", format!("{code}\t\t{field}\t{code}"), BTreeMap::new()),
        ("rs:b", format!("{code}\t"), BTreeMap::new()),
        ("rs:b", format!("{code}\t\t{field}"), BTreeMap::new()),
        ("rs:b", format!("stale\t\t{field}\tstale"), BTreeMap::new()),
        ("rs:c", format!("{code}\t\t{field}\t{code}"), BTreeMap::new()),
        ("other:b", format!("{code}\t\t{field}\t{code}"), BTreeMap::new()),
    ] {
        let store = Memory::default();
        store.save_feedback(LISTING_NOTE_KIND, &[source.into()], &format!("{source}\t{fields}")).unwrap();
        let actual = answering_roles(&store, &Blobs::default(), Path::new("/missing-worktree"), &FileStates::default(), &runners);
        assert_eq!(actual, Ok(expected), "{source}, {fields:?}");
    }
}

#[test]
fn newest_non_answering_note_blocks_older_roles() {
    let runners = [RunnerConfig {
        name: "rs".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None,
    }];
    let code = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let field = r#"{"b/src/lib.rs":"ProductWithTests"}"#;
    for (label, newest) in [
        ("failed", format!("rs:b\t{code}\tfailed")),
        ("unmatched key", format!("rs:b\t{code}\t\t{field}\t{code}\tmissing")),
    ] {
        let store = Memory::default();
        store.save_feedback(LISTING_NOTE_KIND, &["rs:b".into()], &format!("rs:b\t{code}\t\t{field}\t{code}")).unwrap();
        store.save_feedback(LISTING_NOTE_KIND, &["rs:b".into(), "newest".into()], &newest).unwrap();
        assert_eq!(store.findings().unwrap().iter().filter(|(kind, _)| kind == LISTING_NOTE_KIND).count(), 2, "{label}");
        let actual = answering_roles(&store, &Blobs::default(), Path::new("/missing-worktree"), &FileStates::default(), &runners);
        assert_eq!(actual, Ok(BTreeMap::new()), "{label}");
    }
}
