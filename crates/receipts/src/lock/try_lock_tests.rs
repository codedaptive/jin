use super::try_lock;

#[test]
fn a_second_open_can_only_lock_after_unlock() {
    let path = tempfile::NamedTempFile::new().unwrap();
    let other = path.reopen().unwrap();
    assert!(try_lock(path.as_file()).unwrap());
    assert!(!try_lock(&other).unwrap());
    path.as_file().unlock().unwrap();
    assert!(try_lock(&other).unwrap());
}
