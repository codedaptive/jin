// codechi:test zit
use cjin_runner::{share_copy, sweep_copies};
use std::{fs::File, time::{Duration, SystemTime}};

#[test]
fn sweep_copies_removes_only_unused_idle_copies() {
    for case in ["idle", "held", "used", "fresh", "partial"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(if case == "partial" { "x.partial" } else { "copy" });
        let file = File::create(&path).unwrap();
        if case != "fresh" {
            file.set_modified(SystemTime::now() - Duration::from_secs(2 * 24 * 3600)).unwrap();
        }
        drop(file);
        let held = if case == "held" || case == "used" {
            Some(share_copy(&path).unwrap())
        } else {
            None
        };
        if case == "held" {
            File::open(&path).unwrap()
                .set_modified(SystemTime::now() - Duration::from_secs(2 * 24 * 3600)).unwrap();
        }
        let held = if case == "used" { drop(held); None } else { held };
        sweep_copies(dir.path());
        assert_eq!(path.is_file(), case != "idle", "{case}");
        drop(held);
    }
}
