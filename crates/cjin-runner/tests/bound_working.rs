// codechi:test zit
use cjin_runner::{HeldLock, bound_working};
use std::{fs::{self, File}, time::{Duration, SystemTime}};

#[test]
fn bound_working_removes_idle_and_least_recently_used_folders() {
    let cases: &[(&str, usize, usize, &[bool])] = &[
        ("idle", 3, 2, &[false, true, true]),
        ("limit", 9, 8, &[false, true, true, true, true, true, true, true, true]),
        ("held", 9, 8, &[true, false, true, true, true, true, true, true, true]),
        ("keep", 9, 0, &[true, false, true, true, true, true, true, true, true]),
        ("mixed", 9, 8, &[false, true, true, true, true, true, true, true, true]),
        ("mixed_cargo", 9, 8, &[false, true, true, true, true, true, true, true, true]),
        ("foreign", 11, 10, &[true, true, false, true, true, true, true, true, true, true, true]),
        ("unlocked", 9, 8, &[true, false, true, true, true, true, true, true, true]),
        ("keep_marked", 3, 0, &[true, true, true]),
    ];
    let mut failed = Vec::new();
    for &(case, count, keep, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let state = dir.path();
            let now = SystemTime::now();
            let folders: Vec<_> = (0..count).map(|i| {
                let swift = (case == "mixed" && i < 4)
                    || (case == "mixed_cargo" && i >= 4)
                    || (case == "foreign" && i == 1);
                let path = if swift {
                    state.join(format!("swift/work/key/package/{i}"))
                } else {
                    state.join(format!("cargo-work/{i}"))
                };
                fs::create_dir_all(&path).unwrap();
                if !(case == "foreign" && i < 2) {
                    let marker = if swift { state.join("swift/work/key/.cjin-folder") } else { path.join(".cjin-folder") };
                    File::create(marker).unwrap();
                }
                let age = if (case == "idle" || case == "keep_marked") && i == 0
                    || case == "foreign" && i < 2 { 25 * 3600 } else { (count - i) as u64 * 60 };
                if case == "unlocked" && i == 0 {
                    File::open(&path).unwrap().set_modified(now - Duration::from_secs(age)).unwrap();
                } else {
                    File::create(path.join(".cjin-lock")).unwrap()
                        .set_modified(now - Duration::from_secs(age)).unwrap();
                }
                path
            }).collect();
            let held = (case == "held").then(|| {
                HeldLock::try_hold(File::options().read(true).write(true)
                    .open(folders[0].join(".cjin-lock")).unwrap()).unwrap()
            });
            bound_working(state, &folders[keep]);
            for (folder, &exists) in folders.iter().zip(expected) {
                assert_eq!(folder.is_dir(), exists, "{case}: {}", folder.display());
            }
            if case == "keep_marked" {
                let modified = fs::metadata(folders[keep].join(".cjin-lock")).unwrap().modified().unwrap();
                assert!(modified >= SystemTime::now() - Duration::from_secs(60), "{case}: keep lock was not marked used");
            }
            drop(held);
        });
        if result.is_err() {
            failed.push(case);
        }
        println!("{case}: {}", if result.is_ok() { "PASS" } else { "FAIL" });
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
