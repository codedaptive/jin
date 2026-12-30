// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{Row, RowSource, RunEvidence, OUT};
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
        .rows_from_reads(&[read.to_path_buf()].into(), &Default::default(), &Default::default(), &Default::default(), &Default::default())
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
        ("dot folder", "a/.cache/x", true),
        ("target folder", "target/x", true),
        ("python cache", "a/__pycache__/x", true),
        ("git folder", ".git/x", true),
        ("pytest cache", "a/.pytest_cache/x", true),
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
        let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
        for path in [&ext, &ext.join("a"), &ext.join("a/b"), &file] {
            settle(path);
        }
        let started = SystemTime::now();
        let rows = folder_rows(&evaluator, &file, &name);
        assert_eq!(rows.len(), 1, "{label}: folder row");
        assert!(rows[0].hash.starts_with("names:"), "{label}: {:?}", rows[0]);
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
        let expected = if changed { Some(name) } else { None };
        assert_eq!(evaluator.changed_since(&rows, started, None), expected, "{label}");
    }
}

#[test]
fn a_declared_folder_with_identical_names_and_empty_evidence_holds() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let name = ext.to_string_lossy().into_owned();
    let file = ext.join("f.bin");
    std::fs::write(&file, "data").unwrap();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let rows = folder_rows(&evaluator, &file, &name);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].hash.starts_with("names:"));
    let transient = ext.join("transient");
    std::fs::write(&transient, "data").unwrap();
    std::fs::remove_file(transient).unwrap();
    assert_eq!(evaluator.changed_since(&rows, SystemTime::UNIX_EPOCH, Some(&RunEvidence::default())), None);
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
        let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
        settle(&ext);
        settle(&ext.join("sub"));
        let started = SystemTime::now();
        let rows = folder_rows(&evaluator, &ext.join("t1"), &name);
        assert_eq!(rows.len(), 1, "{label}: folder row");
        assert!(rows[0].hash.starts_with("names:"), "{label}: {:?}", rows[0]);
        if !loop_link {
            std::fs::remove_file(&link).unwrap();
            symlink(ext.join("t2"), &link).unwrap();
        }
        let expected = if loop_link { None } else { Some(name) };
        assert_eq!(evaluator.changed_since(&rows, started, None), expected, "{label}");
    }
}

#[cfg(unix)]
macro_rules! declared_link_changes {
    ($( $test:ident: $action:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                use std::os::unix::fs::symlink;

                let tmp = tempfile::tempdir().unwrap();
                let outside = tempfile::tempdir().unwrap();
                let top = tmp.path().canonicalize().unwrap();
                let root = outside.path().canonicalize().unwrap();
                let real_a = root.join("real_a");
                let real_b = root.join("real_b");
                let link = root.join("link");
                std::fs::create_dir(&real_a).unwrap();
                std::fs::create_dir(&real_b).unwrap();
                std::fs::write(real_a.join("f"), "data").unwrap();
                std::fs::write(real_b.join("f"), "data").unwrap();
                symlink(&real_a, &link).unwrap();
                let name = link.to_string_lossy().into_owned();
                let first = Evaluator::new(&top).with_outside(&[name.clone()], None).now(OUT, &name).hash;
                assert!(first.starts_with("names:"), "{}: {first:?}", $action);
                match $action {
                    "add file" => std::fs::write(real_a.join("g"), "data").unwrap(),
                    "retarget" => {
                        std::fs::remove_file(&link).unwrap();
                        symlink(&real_b, &link).unwrap();
                    }
                    _ => unreachable!(),
                }
                let second = Evaluator::new(&top).with_outside(&[name.clone()], None).now(OUT, &name).hash;
                assert!(second.starts_with("names:"), "{}: {second:?}", $action);
                assert_ne!(first, second, "{}", $action);
            }
        )+
    };
}

#[cfg(unix)]
declared_link_changes! {
    declared_link_folder_changes_when_a_file_is_added: "add file",
    declared_link_folder_changes_when_retargeted: "retarget",
}

#[cfg(target_os = "macos")]
#[test]
fn declared_link_under_noncanonical_ancestor_changes_when_retargeted() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let outside = tempfile::tempdir_in("/tmp").unwrap();
    assert_ne!(outside.path(), outside.path().canonicalize().unwrap());
    let real_a = outside.path().join("real_a");
    let real_b = outside.path().join("real_b");
    let link = outside.path().join("link");
    std::fs::create_dir(&real_a).unwrap();
    std::fs::create_dir(&real_b).unwrap();
    std::fs::write(real_a.join("f"), "data").unwrap();
    std::fs::write(real_b.join("f"), "data").unwrap();
    symlink(&real_a, &link).unwrap();
    let name = link.to_string_lossy().into_owned();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let first = evaluator.now(OUT, &name).hash;
    assert!(first.starts_with("names:"), "{first:?}");
    assert_eq!(evaluator.outside_files(), vec![link.join("f").to_string_lossy().into_owned()]);
    std::fs::remove_file(&link).unwrap();
    symlink(&real_b, &link).unwrap();
    let second = Evaluator::new(&top).with_outside(&[name.clone()], None).now(OUT, &name).hash;
    assert!(second.starts_with("names:"), "{second:?}");
    assert_ne!(first, second);
}

#[cfg(target_os = "macos")]
#[test]
fn declared_link_with_two_parent_spellings_is_unchanged() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let outside = tempfile::tempdir_in("/tmp").unwrap();
    let real = outside.path().join("real");
    let link = outside.path().join("link");
    std::fs::create_dir(&real).unwrap();
    std::fs::write(real.join("f"), "data").unwrap();
    symlink(&real, &link).unwrap();
    let canonical_parent = outside.path().canonicalize().unwrap();
    let tmp_spelling = link.to_string_lossy().into_owned();
    let private_spelling = canonical_parent.join("link").to_string_lossy().into_owned();
    assert_ne!(tmp_spelling, private_spelling);
    let evaluator = Evaluator::new(&top).with_outside(&[tmp_spelling.clone(), private_spelling.clone()], None);
    let row_tmp = evaluator.now(OUT, &tmp_spelling);
    let row_private = evaluator.now(OUT, &private_spelling);
    assert!(row_tmp.hash.starts_with("names:"), "{:?}", row_tmp);
    assert!(row_private.hash.starts_with("names:"), "{:?}", row_private);
    settle(&real);
    settle(&real.join("f"));
    let started = SystemTime::now();
    assert_eq!(evaluator.changed_since(&[row_tmp, row_private], started, None), None);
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
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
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
    let first = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let rows = folder_rows(&first, &file, &name);
    assert_eq!(rows.len(), 1, "folder row");
    assert!(rows[0].hash.starts_with("names:"), "{:?}", rows[0]);
    std::fs::write(ext.join("new.bin"), "new").unwrap();
    let second = Evaluator::new(&top).with_outside(&[name], None);
    assert_ne!(second.current(&rows[0]), rows[0].hash);
}
