use crate::RunFolder;

#[test]
fn make_gives_each_run_a_distinct_locked_folder() {
    let root = tempfile::tempdir().unwrap();
    let parent = root.path().join("work");
    let first = RunFolder::make(&parent, "run-").unwrap();
    let second = RunFolder::make(&parent, "run-").unwrap();
    assert_ne!(first.path(), second.path());
    for path in [first.path(), second.path()] {
        assert_eq!(path.parent(), Some(parent.as_path()));
        assert!(path.file_name().unwrap().to_str().unwrap().starts_with("run-"));
        assert!(path.is_dir());
        assert!(path.join(".cjin-lock").is_file());
    }
}

#[test]
fn drop_removes_the_whole_folder() {
    let parent = tempfile::tempdir().unwrap();
    let folder = RunFolder::make(parent.path(), "run-").unwrap();
    std::fs::write(folder.path().join("artifact"), "data").unwrap();
    drop(folder);
    assert_eq!(std::fs::read_dir(parent.path()).unwrap().count(), 0);
}
