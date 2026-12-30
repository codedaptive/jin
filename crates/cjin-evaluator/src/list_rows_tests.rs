use super::directories;
use std::io::ErrorKind::PermissionDenied;

#[test]
fn a_failed_open_lists_nothing_and_a_failed_entry_is_flagged_beside_the_valid_folders() {
    for (case, entries, expected) in [
        ("unreadable folder", Err(PermissionDenied.into()), None),
        ("empty folder", Ok(vec![]), Some((vec![], false))),
        ("bad entry", Ok(vec![Ok("a"), Err(PermissionDenied.into()), Ok("b")]), Some((vec!["a".to_owned(), "b".to_owned()], true))),
    ] {
        assert_eq!(directories(entries, &|| true, |name: &str| Some(name.to_owned())), expected, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn walk_listing_records_a_folder_with_a_malformed_name_as_unreadable() {
    use cjin_rows::{RowSource, LIST, UNREADABLE};
    use std::ffi::OsString;
    #[cfg(target_os = "linux")]
    use std::os::unix::ffi::OsStringExt;

    for name in [
        OsString::from("x\u{fffd}"),
        #[cfg(target_os = "linux")]
        OsString::from_vec(vec![b'x', 0xff]),
    ] {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join(&name)).unwrap();
        std::fs::create_dir(folder.path().join("sibling")).unwrap();
        let rows = super::super::Evaluator::new(folder.path()).list_rows(".");
        let root = rows.iter().find(|row| row.kind == LIST && row.name == ".").unwrap();
        assert_eq!(root.hash, UNREADABLE, "{name:?}");
        let sibling = rows.iter().find(|row| row.kind == LIST && row.name == "sibling").unwrap();
        assert_eq!(sibling.hash, "names:e3b0c44298fc1c149afbf4c8", "{name:?}");
    }
}
