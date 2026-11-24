use crate::parse_changes_status::parse_changes_status;
use crate::{ChangeKind, ChangedPath};

#[test]
fn unit_a_maps_status_prefixes_and_keeps_path_bytes_and_order() {
    assert_eq!(
        parse_changes_status("A123\0 new é \0D42\0gone\0M\0dir/file\0T\0type\0"),
        vec![
            ChangedPath { path: " new é ".into(), kind: ChangeKind::Added },
            ChangedPath { path: "gone".into(), kind: ChangeKind::Deleted },
            ChangedPath { path: "dir/file".into(), kind: ChangeKind::Changed },
            ChangedPath { path: "type".into(), kind: ChangeKind::Changed },
        ]
    );
}

#[test]
fn unit_a_rename_and_copy_take_old_then_new_path() {
    assert_eq!(
        parse_changes_status("R096\0 old é \0new é\0C075\0source\0copy\0A\0after\0"),
        vec![
            ChangedPath { path: "new é".into(), kind: ChangeKind::Renamed { from: " old é ".into() } },
            ChangedPath { path: "copy".into(), kind: ChangeKind::Renamed { from: "source".into() } },
            ChangedPath { path: "after".into(), kind: ChangeKind::Added },
        ]
    );
}

#[test]
fn unit_a_empty_fields_are_dropped() {
    assert_eq!(
        parse_changes_status("\0A\0\0one\0\0D\0two\0\0"),
        vec![
            ChangedPath { path: "one".into(), kind: ChangeKind::Added },
            ChangedPath { path: "two".into(), kind: ChangeKind::Deleted },
        ]
    );
    assert_eq!(parse_changes_status("\0\0"), Vec::<ChangedPath>::new());
}

#[test]
fn unit_a_missing_path_ends_the_list() {
    let first = vec![ChangedPath { path: "one".into(), kind: ChangeKind::Added }];
    assert_eq!(parse_changes_status("A\0one\0D\0"), first);
    assert_eq!(parse_changes_status("A\0one\0R100\0old\0"), first);
    assert_eq!(parse_changes_status("A\0one\0C075\0"), first);
}
