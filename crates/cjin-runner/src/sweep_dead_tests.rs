use crate::{RunFolder, sweep_dead};
use std::fs;

#[test]
fn sweep_dead_removes_only_matching_folders_with_an_unheld_lock() {
    let parent = tempfile::tempdir().unwrap();
    let live = RunFolder::make(parent.path(), "ccjin-").unwrap();
    let dead = parent.path().join("ccjin-dead");
    let left_aside = parent.path().join(".old-ccjin-dead-1-2");
    let other = parent.path().join("other-dead");
    let unmarked = parent.path().join("ccjin-unmarked");
    for path in [&dead, &left_aside, &other] {
        fs::create_dir(path).unwrap();
        fs::write(path.join(".cjin-lock"), "").unwrap();
    }
    fs::create_dir(&unmarked).unwrap();

    sweep_dead(parent.path(), "ccjin-");

    for (path, stays) in
        [(live.path(), true), (&dead, false), (&left_aside, false), (&other, true), (&unmarked, true)]
    {
        assert_eq!(path.try_exists().unwrap(), stays, "{}", path.display());
    }
    assert!(!unmarked.join(".cjin-lock").exists());
}
