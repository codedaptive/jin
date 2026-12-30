// codechi:test zut
use crate::declaration_free_code_tests::{Blobs, FREE, ORIGINAL, ZIT};
use crate::{remember_listing, remember_listing_note, remember_listing_roles};
use cjin_cases::{FileRole, FileRoles};
use cjin_repo::FileStates;
use cjin_runner::RunFault;
use cjin_store::{Deadline, History, LISTING_NOTE_KIND};
use std::path::Path;
use std::time::Duration;
use store_memory::Memory;

#[test]
fn listing_note_wrappers_return_the_latched_store_error() {
    let top = Path::new("/missing-worktree");
    let states = FileStates(Default::default());
    let store = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    let error = store.findings().unwrap_err();
    assert_eq!(remember_listing(&store, &states, "py:a", Some("failed")), Err(error.clone()));
    let noted = remember_listing_note(&store, &Blobs::default(), top, &states, "py:a", Some("failed"), None);
    assert_eq!(noted, Err(RunFault::Failed(error)));
}

#[test]
fn listing_notes_keep_the_roles_and_declaration_free_code_together() {
    let top = Path::new("/missing-worktree");
    let states = FileStates([("a/test.py".into(), format!("{ZIT}+x"))].into());
    let roles = FileRoles([("a/test.py".into(), FileRole::TestFile)].into());
    let fields = format!("\t{{\"a/test.py\":\"TestFile\"}}\t{FREE}");
    for (label, prior, supplied, why, expected, reads) in [
        ("fresh", None, Some(&roles), None, fields.as_str(), 1),
        ("failure", None, Some(&roles), Some("bad\tfile\n"), "bad file ", 0),
        ("carry", Some(None), None, None, fields.as_str(), 0),
        ("after failure", Some(Some("prior failure")), None, None, "", 0),
        ("no earlier note", None, None, None, "", 0),
    ] {
        let repo = Blobs::default();
        let store = Memory::default();
        if let Some(reason) = prior {
            remember_listing_roles(&store, &repo, top, &states, "py:a", reason, &roles).unwrap();
        }
        repo.0.set(0);
        if supplied.is_some() {
            remember_listing_note(&store, &repo, top, &states, "py:a", why, supplied).unwrap();
        } else {
            remember_listing(&store, &states, "py:a", why).unwrap();
        }
        assert_eq!(repo.0.get(), reads, "{label}");
        assert_eq!(store.findings().unwrap().pop(), Some((LISTING_NOTE_KIND.into(), format!("py:a\t{ORIGINAL}\t{expected}"))), "{label}");
    }
}
