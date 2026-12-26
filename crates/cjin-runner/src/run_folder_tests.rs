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
        let lock = parent.join(format!("{}.cjin-lock", path.file_name().unwrap().to_string_lossy()));
        assert!(lock.is_file());
        assert!(matches!(std::fs::File::open(lock).unwrap().try_lock(), Err(std::fs::TryLockError::WouldBlock)));
        assert!(!path.join(".cjin-lock").exists());
    }
}

#[test]
fn drop_removes_the_whole_folder() {
    let parent = tempfile::tempdir().unwrap();
    let folder = RunFolder::make(parent.path(), "run-").unwrap();
    let path = folder.path().display().to_string();
    std::fs::write(folder.path().join("artifact"), "data").unwrap();
    drop(folder);
    assert_eq!(std::fs::read_dir(parent.path()).unwrap().count(), 0);
    let lines: Vec<_> = crate::take_removal_lines().into_iter().filter(|line| line.contains(&path)).collect();
    assert_eq!(lines, Vec::<String>::new());
}

#[test]
fn run_name_is_eight_base36_characters_of_the_value() {
    for (value, expected) in [
        (0, "00000000"),
        (35, "0000000z"),
        (36, "00000010"),
        (1295, "000000zz"),
        (2_821_109_907_455, "zzzzzzzz"),
        (2_821_109_907_456, "00000000"),
        (2_821_109_907_492, "00000010"),
    ] {
        assert_eq!(super::run_name(value), expected, "value {value}");
    }

    let values = (0..5000)
        .chain((1..=8).flat_map(|exponent| {
            let power = 36_u64.pow(exponent);
            [power - 1, power, power + 1]
        }))
        .chain([u64::MAX - 2, u64::MAX - 1, u64::MAX]);
    for value in values {
        let name = super::run_name(value);
        assert_eq!(name.len(), 8, "value {value}: {name}");
        assert!(name.bytes().all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase()), "value {value}: {name}");
    }
}
