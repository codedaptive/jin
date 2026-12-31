// codechi:test zit
use cjin_runner::{sweep_unplaced, HeldLock};
use std::fs::{self, File};

#[test]
fn sweep_unplaced_removes_only_free_placing_folders() {
    for (name, kept) in [
        (".tmp-a", false),
        (".old-b", false),
        (".tmp-c", true),
        (".tmp-d", true),
        ("keep", true),
        (".tmp-f", true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        let mut held = None;
        if name == ".tmp-f" {
            File::create(&path).unwrap();
        } else {
            fs::create_dir(&path).unwrap();
            if name != ".tmp-d" {
                let lock = File::create(path.join(".cjin-lock")).unwrap();
                if name == ".tmp-c" {
                    held = Some(HeldLock::try_hold(lock).unwrap());
                }
            }
        }
        sweep_unplaced(dir.path());
        assert_eq!(path.try_exists().unwrap(), kept, "{name}");
        drop(held);
    }
}
