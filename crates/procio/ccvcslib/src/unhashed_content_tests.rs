use crate::unhashed_content::unhashed_content;
use crate::PathContent;
use crate::test_temp_dir::TempDir;
use std::fs;

#[test]
fn zut_unhashed_content_classifies_missing_path() {
    let dir = TempDir::new("unhashed-missing");
    assert_eq!(unhashed_content(&dir.join("missing")), Some(PathContent::Missing));
}

#[test]
fn zut_unhashed_content_classifies_folder() {
    let dir = TempDir::new("unhashed-folder");
    fs::create_dir(dir.join("folder")).unwrap();
    assert_eq!(unhashed_content(&dir.join("folder")), Some(PathContent::Folder));
}

#[test]
fn zut_unhashed_content_leaves_file_to_hash() {
    let dir = TempDir::new("unhashed-file");
    fs::write(dir.join("file"), b"hello\n").unwrap();
    assert_eq!(unhashed_content(&dir.join("file")), None);
}

#[cfg(unix)]
#[test]
fn zut_unhashed_content_leaves_symlink_to_folder_to_hash() {
    use std::os::unix::fs::symlink;
    let dir = TempDir::new("unhashed-folder-link");
    fs::create_dir(dir.join("folder")).unwrap();
    symlink(dir.join("folder"), dir.join("link")).unwrap();
    assert_eq!(unhashed_content(&dir.join("link")), None);
}

#[cfg(unix)]
#[test]
fn zut_unhashed_content_leaves_dangling_symlink_to_hash() {
    use std::os::unix::fs::symlink;
    let dir = TempDir::new("unhashed-dangling-link");
    symlink(dir.join("missing"), dir.join("link")).unwrap();
    assert_eq!(unhashed_content(&dir.join("link")), None);
}
