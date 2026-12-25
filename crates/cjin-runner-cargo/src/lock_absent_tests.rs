use super::not_yet_known;
use std::path::Path;

#[test]
fn lock_absent_names_an_untracked_lock_only_a_read_only_call_may_not_write() {
    let update = "error: cannot update the lock file /my repo/Cargo.lock because --locked was passed to prevent this";
    let create = "error: cannot create the lock file /my repo/Cargo.lock because --locked was passed to prevent this";
    let stale = "error: the lock file /my repo/Cargo.lock needs to be updated but --locked was passed to prevent this";
    let unrelated = "error: failed to parse the lock file /my repo/Cargo.lock";
    let (absent, outdated) = (Some("no Cargo.lock"), Some("Cargo.lock needs updating"));
    for (case, read_only, tracked, refusal, on_disk, reason) in [
        ("update, no lock", true, false, update, false, absent),
        ("update, lock on disk", true, false, update, true, outdated),
        ("create, no lock", true, false, create, false, absent),
        ("needs update, no lock", true, false, stale, false, absent),
        ("needs update, lock on disk", true, false, stale, true, outdated),
        ("tracked", true, true, create, false, None),
        ("not read-only", false, false, create, false, None),
        ("unrelated", true, false, unrelated, true, None),
    ] {
        let error = format!("cargo metadata exited with exit status: 101:\n{refusal}\nmore output");
        let said = not_yet_known(read_only, tracked, &error, |lock| {
            assert_eq!(lock, Path::new("/my repo/Cargo.lock"), "{case}");
            on_disk
        });
        assert_eq!(said.is_some(), reason.is_some(), "{case}: {said:?}");
        if let (Some(said), Some(reason)) = (said, reason) {
            assert!(said.starts_with("/my repo/Cargo.lock: "), "{case}: {said}");
            assert!(said.contains(reason), "{case}: {said}");
            assert!(said.contains("Next: cjin prove"), "{case}: {said}");
            assert_eq!(cjin_cases::ToolFault::from_text(&said), None, "{case}: {said}");
        }
    }
}
