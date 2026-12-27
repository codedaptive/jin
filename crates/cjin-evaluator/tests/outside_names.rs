// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{Row, RowSource, OUT};
use std::path::Path;
use std::time::{Duration, SystemTime};

fn settle(path: &Path) {
    let modified = std::fs::metadata(path).unwrap().modified().unwrap();
    let deadline = modified + cjin_rows::change_margin(modified);
    while SystemTime::now() <= deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn folder_rows(evaluator: &Evaluator, read: &Path, name: &str) -> Vec<Row> {
    evaluator
        .rows_from_reads(&[read.to_path_buf()].into(), &Default::default(), &Default::default(), &Default::default())
        .rows
        .into_iter()
        .filter(|row| row.kind == OUT && row.name == name)
        .collect()
}

#[test]
fn a_name_added_at_any_depth_under_a_declared_folder_is_a_change() {
    let cases = [
        ("add a nested folder", "add_folder", true),
        ("remove a nested file", "remove_file", true),
        ("rewrite file bytes", "rewrite", false),
        ("dot folder", "a/.cache/x", false),
        ("target folder", "target/x", false),
        ("python cache", "a/__pycache__/x", false),
        ("git folder", ".git/x", false),
        ("pytest cache", "a/.pytest_cache/x", false),
    ];
    for (label, action, changed) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let ext = outside.path().canonicalize().unwrap();
        let name = ext.to_string_lossy().into_owned();
        std::fs::create_dir_all(ext.join("a/b")).unwrap();
        let file = ext.join("a/b/f.bin");
        std::fs::write(&file, "first").unwrap();
        let evaluator = Evaluator::new(&top).with_outside(&[name.clone()]);
        for path in [&ext, &ext.join("a"), &ext.join("a/b"), &file] {
            settle(path);
        }
        let started = SystemTime::now();
        match action {
            "add_folder" => std::fs::create_dir(ext.join("a/c")).unwrap(),
            "remove_file" => std::fs::remove_file(&file).unwrap(),
            "rewrite" => std::fs::write(&file, "other bytes").unwrap(),
            path => {
                let path = ext.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, "cache").unwrap();
            }
        }
        let rows = folder_rows(&evaluator, &file, &name);
        assert_eq!(rows.len(), 1, "{label}: folder row");
        assert!(rows[0].hash.starts_with("names:"), "{label}: {:?}", rows[0]);
        let expected = if changed { Some(name) } else { None };
        assert_eq!(evaluator.changed_since(&rows, started), expected, "{label}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_under_a_declared_folder_is_kept_with_its_target() {
    use std::os::unix::fs::symlink;

    for (label, loop_link) in [("repoint link", false), ("link to ancestor", true)] {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let ext = outside.path().canonicalize().unwrap();
        let name = ext.to_string_lossy().into_owned();
        std::fs::write(ext.join("t1"), "one").unwrap();
        std::fs::write(ext.join("t2"), "two").unwrap();
        std::fs::create_dir(ext.join("sub")).unwrap();
        let link = if loop_link { ext.join("sub/up") } else { ext.join("link") };
        if loop_link {
            symlink(&ext, &link).unwrap();
        } else {
            symlink(ext.join("t1"), &link).unwrap();
        }
        let evaluator = Evaluator::new(&top).with_outside(&[name.clone()]);
        settle(&ext);
        settle(&ext.join("sub"));
        let started = SystemTime::now();
        if !loop_link {
            std::fs::remove_file(&link).unwrap();
            symlink(ext.join("t2"), &link).unwrap();
        }
        let rows = folder_rows(&evaluator, &ext.join("t1"), &name);
        assert_eq!(rows.len(), 1, "{label}: folder row");
        assert!(rows[0].hash.starts_with("names:"), "{label}: {:?}", rows[0]);
        let expected = if loop_link { None } else { Some(name) };
        assert_eq!(evaluator.changed_since(&rows, started), expected, "{label}");
    }
}

#[cfg(unix)]
#[test]
fn an_unreadable_folder_under_a_declared_folder_makes_the_row_unreadable() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let name = ext.to_string_lossy().into_owned();
    let file = ext.join("f.bin");
    std::fs::write(&file, "data").unwrap();
    let locked = ext.join("locked");
    std::fs::create_dir(&locked).unwrap();
    let permissions = std::fs::metadata(&locked).unwrap().permissions();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let unlistable = std::fs::read_dir(&locked).is_err();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()]);
    let rows = folder_rows(&evaluator, &file, &name);
    std::fs::set_permissions(&locked, permissions).unwrap();
    assert!(unlistable, "locked folder must be unlistable");
    assert_eq!(rows.len(), 1, "unreadable folder row");
    assert!(rows[0].hash.starts_with("unreadable:names:"), "{:?}", rows[0]);
}

#[test]
fn a_later_call_sees_a_name_added_between_calls() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let name = ext.to_string_lossy().into_owned();
    let file = ext.join("f.bin");
    std::fs::write(&file, "data").unwrap();
    let first = Evaluator::new(&top).with_outside(&[name.clone()]);
    let rows = folder_rows(&first, &file, &name);
    assert_eq!(rows.len(), 1, "folder row");
    assert!(rows[0].hash.starts_with("names:"), "{:?}", rows[0]);
    std::fs::write(ext.join("new.bin"), "new").unwrap();
    let second = Evaluator::new(&top).with_outside(&[name]);
    assert_ne!(second.current(&rows[0]), rows[0].hash);
}
