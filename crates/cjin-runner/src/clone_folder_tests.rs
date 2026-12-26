use super::clone_folder;
use std::{fs, io::ErrorKind, time::{Duration, UNIX_EPOCH}};

#[cfg(unix)]
#[test]
fn clone_folder_copies_tree_without_following_symlinks_and_skips_entries() {
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("from");
    let into = dir.path().join("into");
    fs::create_dir_all(from.join("tree/nested")).unwrap();
    fs::create_dir(&into).unwrap();
    fs::write(from.join("tree/nested/file"), b"contents\0").unwrap();
    fs::write(from.join("skip"), b"not copied").unwrap();
    std::os::unix::fs::symlink("nested/file", from.join("tree/link")).unwrap();
    let stamp = UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    fs::File::options().write(true).open(from.join("tree/nested/file")).unwrap().set_modified(stamp).unwrap();
    clone_folder(&from, &into, &["skip"]).unwrap();
    assert_eq!(fs::read(into.join("tree/nested/file")).unwrap(), b"contents\0");
    assert_eq!(fs::read_link(into.join("tree/link")).unwrap(), std::path::Path::new("nested/file"));
    assert_eq!(fs::metadata(into.join("tree/nested/file")).unwrap().modified().unwrap(), stamp);
    assert!(!into.join("skip").exists());
    fs::write(into.join("tree/nested/file"), b"existing").unwrap();
    assert_eq!(clone_folder(&from, &into, &["skip"]).unwrap_err().kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs::read(into.join("tree/nested/file")).unwrap(), b"existing");
}
