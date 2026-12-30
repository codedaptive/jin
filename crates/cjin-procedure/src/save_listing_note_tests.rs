// codechi:test zut
use crate::declaration_free_code_tests::Blobs;
use crate::{newest_kept_roles, remember_listing_note, remember_listing_roles};
use cjin_cases::{FileRole, FileRoles};
use cjin_repo::FileStates;
use cjin_store::{History, LISTING_NOTE_KIND};
use std::path::Path;
use store_memory::Memory;

#[test]
fn unreadable_listing_saves_failure_without_roles_and_clean_with_roles() {
    let top = Path::new("/missing-worktree");
    let states = FileStates([("a/test.py".into(), "unreadable:1".into())].into());
    let roles = FileRoles([("a/test.py".into(), FileRole::TestFile)].into());
    for (why, supplied, expected, fields) in [
        (Some("failed"), None, None, "failed"),
        (Some("failed"), Some(&roles), None, "failed"),
        (None, Some(&roles), Some(&roles), "\t{\"a/test.py\":\"TestFile\"}\tunreadable:none"),
    ] {
        let repo = Blobs::default();
        let store = Memory::default();
        remember_listing_roles(&store, &repo, top, &FileStates::default(), "py:a", None, &roles).unwrap();
        remember_listing_note(&store, &repo, top, &states, "py:a", why, supplied).unwrap();
        let findings = store.findings().unwrap();
        assert_eq!(findings.len(), 2, "{why:?}, {supplied:?}");
        assert_eq!(findings[1], (LISTING_NOTE_KIND.into(), format!("py:a\tunreadable:none\t{fields}")));
        assert_eq!(newest_kept_roles(&store, "py:a").unwrap().as_ref(), expected);
        assert_eq!(repo.0.get(), 0);
    }
}
