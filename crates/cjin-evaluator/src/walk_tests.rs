use super::walk::walk;
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn an_entry_error_discards_files_and_pending_folders_together() {
    let root = Path::new("data");
    let leaves = walk(root, |dir| {
        assert_eq!(dir, root);
        Ok([
            Ok((dir.join("file"), false)),
            Ok((dir.join("nested"), true)),
            Err(ErrorKind::PermissionDenied.into()),
        ])
    }).unwrap();
    assert_eq!(leaves, [root.to_path_buf()]);
}

#[test]
fn a_vanished_entry_does_not_hide_its_siblings() {
    let leaves = walk(Path::new("data"), |dir| Ok([
        Ok((dir.join("a"), false)),
        Err(ErrorKind::NotFound.into()),
        Ok((dir.join("b"), false)),
    ])).unwrap();
    assert_eq!(leaves, [Path::new("data/a"), Path::new("data/b")]);
}
