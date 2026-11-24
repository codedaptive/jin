use crate::parse_name_status::parse_name_status;
use crate::{ChangeKind, ChangedPath};

#[test]
fn unit_a_maps_status_pairs_and_preserves_paths_and_order() {
    assert_eq!(
        parse_name_status("A\0new file\0D\0gone\0M\0dir/changed\0T\0type\0"),
        vec![
            ChangedPath { path: "new file".into(), kind: ChangeKind::Added },
            ChangedPath { path: "gone".into(), kind: ChangeKind::Deleted },
            ChangedPath { path: "dir/changed".into(), kind: ChangeKind::Changed },
            ChangedPath { path: "type".into(), kind: ChangeKind::Changed },
        ]
    );
}

#[test]
fn unit_a_empty_trailing_token_ends_the_list() {
    assert_eq!(parse_name_status(""), Vec::<ChangedPath>::new());
    assert_eq!(
        parse_name_status("A\0one\0\0D\0ignored\0"),
        vec![ChangedPath { path: "one".into(), kind: ChangeKind::Added }]
    );
}
