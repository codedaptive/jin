// codechi:test zit
use cjin_runner::{HeldLock, bound_working};
use std::{fs::{self, File}, time::{Duration, SystemTime}};

#[test]
fn bound_working_removes_idle_and_least_recently_used_folders() {
    for case in ["idle", "limit", "held", "keep", "mixed"] {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path();
        let now = SystemTime::now();
        let count = if case == "idle" { 3 } else { 9 };
        let folders: Vec<_> = (0..count).map(|i| {
            let path = if case == "mixed" && i < 4 {
                state.join(format!("work/key/package/{i}"))
            } else {
                state.join(format!("cargo-work/{i}"))
            };
            fs::create_dir_all(&path).unwrap();
            let lock = File::create(path.join(".cjin-lock")).unwrap();
            let age = if case == "idle" && i == 0 { 25 * 3600 } else { (count - i) * 60 };
            lock.set_modified(now - Duration::from_secs(age)).unwrap();
            path
        }).collect();
        let held = (case == "held").then(|| {
            HeldLock::try_hold(File::options().read(true).write(true)
                .open(folders[0].join(".cjin-lock")).unwrap()).unwrap()
        });
        let keep = if case == "keep" { &folders[0] } else { &folders[count as usize - 1] };
        bound_working(state, keep);
        let removed = if case == "held" || case == "keep" { 1 } else { 0 };
        for (i, folder) in folders.iter().enumerate() {
            assert_eq!(folder.is_dir(), i != removed, "{case}: {}", folder.display());
        }
        drop(held);
    }
}
