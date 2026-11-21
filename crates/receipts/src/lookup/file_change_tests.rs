use super::{ChangeKind, FileChange};

#[test]
fn a_change_holds_its_path_and_kind() {
    let change = FileChange { path: "src/a.rs".into(), change: ChangeKind::Added };
    assert_eq!(change.path, "src/a.rs");
    assert_eq!(change.change, ChangeKind::Added);
}

#[test]
fn changes_with_another_path_or_another_kind_differ() {
    let base = FileChange { path: "src/a.rs".into(), change: ChangeKind::Modified };
    let other_path = FileChange { path: "src/b.rs".into(), change: ChangeKind::Modified };
    let other_kind = FileChange { path: "src/a.rs".into(), change: ChangeKind::Removed };
    assert_ne!(base, other_path);
    assert_ne!(base, other_kind);
    assert_eq!(base, FileChange { path: "src/a.rs".into(), change: ChangeKind::Modified });
}

#[test]
fn a_cloned_change_equals_the_original() {
    let change = FileChange { path: "lib/x.rs".into(), change: ChangeKind::Removed };
    let copy = change.clone();
    assert_eq!(copy, change);
    assert_eq!(copy.path, "lib/x.rs");
}
