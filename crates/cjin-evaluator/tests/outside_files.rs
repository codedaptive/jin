// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{RowSource, OUT};
use std::fs;

#[test]
fn outside_files_lists_declared_members() {
    let cases: &[(&str, &[&str], &[&str], &[&str], bool)] = &[
        ("nested", &["ext/a/b.bin"], &["ext"], &["ext/a/b.bin"], false),
        ("private state", &["ext/state/secret", "ext/sibling"], &["ext"], &["ext/sibling"], false),
        ("caches and dots", &[
            "ext/__pycache__/x", "ext/.pytest_cache/x", "ext/target/x", "ext/.hidden/x", "ext/.git/x",
        ], &["ext"], &[
            "ext/.git/x", "ext/.hidden/x", "ext/.pytest_cache/x", "ext/__pycache__/x", "ext/target/x",
        ], false),
        ("overlapping folders", &["ext/sub/a.bin"], &["ext", "ext/sub"], &["ext/sub/a.bin"], false),
        ("file and folder", &["ext/a.bin"], &["ext", "ext/a.bin"], &["ext/a.bin"], false),
        ("absent declaration", &["ext/a.bin"], &["ext/a.bin", "missing"], &["ext/a.bin", "missing"], false),
        ("walk again", &["ext/a.bin"], &["ext"], &["ext/a.bin", "ext/new.bin"], true),
    ];
    let mut failures = Vec::new();
    for (label, files, declarations, expected, refresh) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let root = outside.path().canonicalize().unwrap();
        fs::create_dir(root.join("ext")).unwrap();
        for name in *files {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"hello\n").unwrap();
        }
        let entries: Vec<String> = declarations.iter().map(|name| root.join(name).to_string_lossy().into_owned()).collect();
        let evaluator = Evaluator::new(&top).excluding(root.join("ext/state")).with_outside(&entries, None);
        if *refresh {
            fs::write(root.join("ext/new.bin"), b"hello\n").unwrap();
            evaluator.walk_outside_again();
        }
        let actual = evaluator.outside_files();
        let wanted: Vec<String> = expected.iter().map(|name| root.join(name).to_string_lossy().into_owned()).collect();
        if actual != wanted {
            failures.push(format!("{label}: expected {wanted:?}, got {actual:?}"));
        }
        for name in &wanted {
            let hash = evaluator.now(OUT, name).hash;
            let expected_hash = if name == &root.join("missing").to_string_lossy().into_owned() {
                "-"
            } else {
                "ce013625030ba8dba906f756967f9e9ca394464a"
            };
            if hash != expected_hash {
                failures.push(format!("{label}: {name} has hash {hash:?}, expected {expected_hash:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn outside_files_prefers_the_direct_name_to_a_linked_subfolder() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let root = outside.path().canonicalize().unwrap();
    fs::create_dir(root.join("ext")).unwrap();
    fs::create_dir(root.join("other")).unwrap();
    fs::write(root.join("other/a.bin"), b"hello\n").unwrap();
    symlink(root.join("other"), root.join("ext/linkdir")).unwrap();
    let entries = ["ext", "other"].map(|name| root.join(name).to_string_lossy().into_owned());
    let evaluator = Evaluator::new(&top).with_outside(&entries, None);
    assert_eq!(evaluator.outside_files(), vec![root.join("other/a.bin").to_string_lossy().into_owned()]);
}

#[cfg(unix)]
#[test]
fn outside_files_lists_a_declared_link_under_the_fewest_links() {
    use std::os::unix::fs::symlink;

    let cases: &[(&str, &[&str], &str)] = &[
        ("link alone", &["l"], "l"),
        ("link and folder", &["l", "other"], "other/f.bin"),
    ];
    let mut failures = Vec::new();
    for (label, declarations, expected) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let top = tmp.path().canonicalize().unwrap();
        let root = outside.path().canonicalize().unwrap();
        fs::create_dir(root.join("other")).unwrap();
        fs::write(root.join("other/f.bin"), b"hello\n").unwrap();
        symlink(root.join("other/f.bin"), root.join("l")).unwrap();
        let entries: Vec<String> = declarations.iter().map(|name| root.join(name).to_string_lossy().into_owned()).collect();
        let evaluator = Evaluator::new(&top).with_outside(&entries, None);
        let name = root.join(expected).to_string_lossy().into_owned();
        let actual = evaluator.outside_files();
        let hash = evaluator.now(OUT, &name).hash;
        if actual != vec![name.clone()] {
            failures.push(format!("{label}: expected {name:?}, got {actual:?}"));
        }
        if hash != "ce013625030ba8dba906f756967f9e9ca394464a" {
            failures.push(format!("{label}: {name} has hash {hash:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(unix)]
#[test]
fn outside_files_names_members_under_a_declared_folder_link() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let root = outside.path().canonicalize().unwrap();
    let real = root.join("real");
    let link = root.join("link");
    fs::create_dir(&real).unwrap();
    fs::write(real.join("f"), b"data").unwrap();
    symlink(&real, &link).unwrap();
    let evaluator = Evaluator::new(&top).with_outside(&[link.to_string_lossy().into_owned()], None);
    assert_eq!(evaluator.outside_files(), vec![link.join("f").to_string_lossy().into_owned()]);
}

#[cfg(target_os = "macos")]
#[test]
fn outside_files_keeps_a_noncanonical_declared_folder_path() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir_in("/tmp").unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let folder = outside.path().join("folder");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("f"), b"data").unwrap();
    assert_ne!(folder, folder.canonicalize().unwrap(), "fixture must use a noncanonical path");
    let name = folder.to_string_lossy().into_owned();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
    assert_eq!(evaluator.outside_files(), vec![folder.join("f").to_string_lossy().into_owned()]);
    let hash = evaluator.now(OUT, &name).hash;
    assert!(hash.starts_with("names:"), "{hash:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn outside_files_prefers_canonical_folder_over_linked_ancestor() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir_in("/tmp").unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let folder = outside.path().join("folder");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("f"), b"data").unwrap();
    let real = folder.canonicalize().unwrap();
    assert_ne!(folder, real, "fixture must use a noncanonical path");
    let entries = [folder.to_string_lossy().into_owned(), real.to_string_lossy().into_owned()];
    let evaluator = Evaluator::new(&top).with_outside(&entries, None);
    assert_eq!(evaluator.outside_files(), vec![real.join("f").to_string_lossy().into_owned()]);
}

#[cfg(unix)]
#[test]
fn outside_files_lists_links_and_special_members() {
    use std::os::unix::fs::symlink;
    use std::os::unix::net::UnixListener;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let root = outside.path().canonicalize().unwrap();
    let ext = root.join("ext");
    fs::create_dir(&ext).unwrap();
    fs::write(root.join("target"), b"hello\n").unwrap();
    symlink(root.join("missing"), ext.join("dangling")).unwrap();
    symlink(root.join("target"), ext.join("file-link")).unwrap();
    let _socket = UnixListener::bind(ext.join("socket")).unwrap();
    let evaluator = Evaluator::new(&top).with_outside(&[ext.to_string_lossy().into_owned()], None);
    let expected: Vec<String> = ["dangling", "file-link", "socket"].map(|name| ext.join(name).to_string_lossy().into_owned()).into();
    let actual = evaluator.outside_files();
    let dangling_hash = evaluator.now(OUT, &expected[0]).hash;
    let link_hash = evaluator.now(OUT, &expected[1]).hash;
    assert_eq!(actual, expected);
    assert_eq!(dangling_hash, "-");
    assert_eq!(link_hash, "ce013625030ba8dba906f756967f9e9ca394464a");
}

#[cfg(unix)]
#[test]
fn outside_files_lists_a_declared_file_whose_parent_is_unsearchable() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let root = outside.path().canonicalize().unwrap();
    let locked = root.join("locked");
    fs::create_dir(&locked).unwrap();
    let member = locked.join("member");
    fs::write(&member, b"hello\n").unwrap();
    let permissions = fs::metadata(&locked).unwrap().permissions();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o600)).unwrap();
    let listable = fs::read_dir(&locked).is_ok();
    let unsearchable = fs::symlink_metadata(&member).is_err();
    let name = member.to_string_lossy().into_owned();
    let evaluator = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let actual = evaluator.outside_files();
    let hash = evaluator.now(OUT, &name).hash;
    fs::set_permissions(&locked, permissions).unwrap();
    assert!(listable && unsearchable, "fixture must be listable but not searchable");
    assert_eq!(actual, vec![name]);
    assert!(hash.starts_with("unreadable"), "{hash:?}");
}

#[cfg(unix)]
#[test]
fn outside_files_lists_a_member_whose_kind_is_unsearchable() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let ext = outside.path().canonicalize().unwrap();
    let locked = ext.join("locked");
    fs::create_dir(&locked).unwrap();
    let member = locked.join("member");
    fs::write(&member, b"hello\n").unwrap();
    let permissions = fs::metadata(&locked).unwrap().permissions();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o600)).unwrap();
    let listable = fs::read_dir(&locked).is_ok();
    let unsearchable = fs::symlink_metadata(&member).is_err();
    let evaluator = Evaluator::new(&top).with_outside(&[ext.to_string_lossy().into_owned()], None);
    let name = member.to_string_lossy().into_owned();
    let actual = evaluator.outside_files();
    let hash = evaluator.now(OUT, &name).hash;
    fs::set_permissions(&locked, permissions).unwrap();
    assert!(listable && unsearchable, "fixture must be listable but not searchable");
    assert_eq!(actual, vec![name]);
    assert!(hash.starts_with("unreadable"), "{hash:?}");
}
