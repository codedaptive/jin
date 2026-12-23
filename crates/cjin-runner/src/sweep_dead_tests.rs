use crate::{RunFolder, sweep_dead};
use std::fs;

#[test]
fn sweep_dead_removes_only_matching_folders_with_an_unheld_lock() {
    let parent = tempfile::tempdir().unwrap();
    let live = RunFolder::make(parent.path(), "run-").unwrap();
    let dead = parent.path().join("run-dead");
    let other = parent.path().join("other-dead");
    let unmarked = parent.path().join("run-unmarked");
    for path in [&dead, &other] {
        fs::create_dir(path).unwrap();
        fs::write(path.join(".cjin-lock"), "").unwrap();
    }
    fs::create_dir(&unmarked).unwrap();

    sweep_dead(parent.path(), "run-");

    for (path, stays) in [(live.path(), true), (&dead, false), (&other, true), (&unmarked, true)] {
        assert_eq!(path.try_exists().unwrap(), stays, "{}", path.display());
    }
    assert!(!unmarked.join(".cjin-lock").exists());
}
