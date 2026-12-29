// codechi:test zut
use crate::answering_note::answering_note;
use crate::declaration_free_code_tests::{Blobs, CHANGED, FREE, ORIGINAL, ZIT};
use crate::kept_listings::KeptListing;
use cjin_cases::{FileRole, FileRoles};
use cjin_repo::FileStates;
use std::path::Path;

#[test]
fn a_clean_note_answers_for_its_code_with_or_without_declarations() {
    let roles = FileRoles([("a/test.py".into(), FileRole::TestFile)].into());
    let note = |code: &str, why: &str, free: Option<&str>| KeptListing {
        source: "py:a".into(), code: code.into(), why: why.into(), roles: Some(roles.clone()),
        free: free.map(str::to_owned), key: None,
    };
    let prior = note("prior", "", Some(FREE));
    let legacy = KeptListing { roles: None, ..note(ORIGINAL, "", None) };
    let wider = FileRoles([("a/".into(), FileRole::TestFile)].into());
    let newer = KeptListing { roles: Some(wider.clone()), ..prior.clone() };
    for (label, id, notes, expected, batches) in [
        ("unchanged", ZIT, vec![note(ORIGINAL, "", Some(FREE))], Some(Some(&roles)), 1),
        ("carried over a body change", ZIT, vec![note(ORIGINAL, "", Some(CHANGED))], None, 1),
        ("declaration", ZIT, vec![prior.clone()], Some(Some(&roles)), 1),
        ("body", CHANGED, vec![prior.clone()], None, 1),
        ("pre-roles", ZIT, vec![legacy.clone()], Some(None), 0),
        ("newest roles-less note", ZIT, vec![prior.clone(), KeptListing { code: "stale".into(), ..legacy }], None, 0),
        ("no reads", ZIT, vec![note(cjin_rows::NO_READS, "", Some(FREE))], None, 0),
        ("no free hash", ZIT, vec![note(ORIGINAL, "", None)], None, 0),
        ("incomplete newer clean", ZIT, vec![prior.clone(), note(ORIGINAL, "", None)], None, 0),
        ("failure note is not an inventory", ZIT, vec![prior.clone(), note(ORIGINAL, "failed", None)], None, 0),
        ("never-equal newest", ZIT, vec![prior.clone(), note(cjin_rows::UNREADABLE, "", Some(FREE))], None, 0),
        ("newest matching clean", ZIT, vec![prior, newer], Some(Some(&wider)), 1),
        ("failure with roles", ZIT, vec![note("prior", "failed", Some(FREE))], None, 0),
        ("failure only", ZIT, vec![note(ORIGINAL, "failed", None)], None, 0),
    ] {
        let repo = Blobs::default();
        let states = FileStates([("a/test.py".into(), format!("{id}+x"))].into());
        let answer = answering_note(&notes, &repo, Path::new("/missing-worktree"), &states, "py:a").unwrap();
        assert_eq!(answer.as_ref().map(Option::as_ref), expected, "{label}");
        assert_eq!(repo.0.get(), batches, "{label}");
    }
}
