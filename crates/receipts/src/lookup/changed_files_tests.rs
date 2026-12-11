use super::{ChangeKind, ChangedFiles, FileChange};

#[test]
fn named_lists_and_not_known_differ() {
    let one = ChangedFiles::Named(vec![FileChange { path: "src/a.rs".into(), change: ChangeKind::Modified }]);
    let other = ChangedFiles::Named(vec![FileChange { path: "src/a.rs".into(), change: ChangeKind::Removed }]);
    assert_ne!(one, other);
    assert_ne!(one, ChangedFiles::NotKnown);
    assert_ne!(ChangedFiles::Named(vec![]), ChangedFiles::NotKnown);
    let same = ChangedFiles::Named(vec![FileChange { path: "src/a.rs".into(), change: ChangeKind::Modified }]);
    assert_eq!(one.clone(), same);
}
