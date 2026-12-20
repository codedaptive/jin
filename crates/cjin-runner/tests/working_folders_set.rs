// codechi:test zit
use cjin_runner::{bound_working, set_working_folders, working_folder_limit};
use std::{fs::{self, File}, time::{Duration, SystemTime}};

#[test]
fn configured_working_folder_limit_bounds_folders() {
    set_working_folders(3);
    assert_eq!(working_folder_limit(), 3);
    let dir = tempfile::tempdir().unwrap();
    let now = SystemTime::now();
    let folders: Vec<_> = (0..4).map(|i| {
        let path = dir.path().join(format!("cargo-work/{i}"));
        fs::create_dir_all(&path).unwrap();
        File::create(path.join(".cjin-folder")).unwrap();
        File::create(path.join(".cjin-lock")).unwrap()
            .set_modified(now - Duration::from_secs((4 - i) * 60)).unwrap();
        path
    }).collect();
    bound_working(dir.path(), &folders[3]);
    for (i, folder) in folders.iter().enumerate() {
        assert_eq!(folder.is_dir(), i != 0, "{}", folder.display());
    }
}
