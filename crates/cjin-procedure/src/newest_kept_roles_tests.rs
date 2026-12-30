// codechi:test zut
use crate::newest_kept_roles;
use cjin_cases::{FileRole, FileRoles};
use cjin_store::{History, LISTING_NOTE_KIND};
use store_memory::Memory;

#[test]
fn newest_note_for_source_supplies_roles() {
    let old = FileRoles([("a/tests/a.rs".into(), FileRole::TestFile)].into());
    let fresh = FileRoles([("a/src/lib.rs".into(), FileRole::ProductWithTests)].into());
    for (source, fields, expected) in [
        ("cargo:a", "stale\t\t{\"a/src/lib.rs\":\"ProductWithTests\"}\tfree", Some(&fresh)),
        ("cargo:b", "code\tfailed", Some(&old)),
        ("cargo:a", "code\tfailed\t{}\tfree", None),
        ("cargo:a", "unreadable:none\tfailed", None),
        ("cargo:a", "code\t", None),
        ("cargo:a", "code\t\t\tfree", None),
        ("cargo:a", "code\t\tgarbage\tfree", None),
    ] {
        let store = Memory::default();
        store.save_feedback(LISTING_NOTE_KIND, &["old".into()], "cargo:a\tcode\t\t{\"a/tests/a.rs\":\"TestFile\"}\tfree").unwrap();
        store.save_feedback(LISTING_NOTE_KIND, &["new".into()], &format!("{source}\t{fields}")).unwrap();
        assert_eq!(newest_kept_roles(&store, "cargo:a").unwrap().as_ref(), expected, "{source}, {fields:?}");
    }
}
