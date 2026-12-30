// codechi:test zut
use crate::declaration_free_code_tests::Blobs;
use crate::keyed_listing_note::keyed_listing_note;
use cjin_discovery::MissingStore;
use cjin_repo::FileStates;
use cjin_store::{History, LISTING_NOTE_KIND};
use std::path::Path;
use store_memory::Memory;

#[test]
fn keyed_note_without_roles_is_padded_and_needs_its_inventory() {
    let code = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    for (why, fields) in [(None, "\t\t\tkey"), (Some("bad"), "bad\t\t\tkey")] {
        let store = Memory::default();
        keyed_listing_note(
            &MissingStore::new(&store), &Blobs::default(), Path::new("/missing-worktree"), &FileStates::default(),
            "py:a", why, (None, Some("key")),
        ).unwrap();
        assert_eq!(store.findings().unwrap(), vec![(LISTING_NOTE_KIND.into(), format!("py:a\t{code}\t{fields}"))]);
    }
}
