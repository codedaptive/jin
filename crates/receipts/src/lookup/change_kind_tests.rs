use super::ChangeKind;

#[test]
fn the_three_kinds_differ_from_each_other() {
    assert_ne!(ChangeKind::Added, ChangeKind::Removed);
    assert_ne!(ChangeKind::Added, ChangeKind::Modified);
    assert_ne!(ChangeKind::Removed, ChangeKind::Modified);
}

#[test]
fn a_copied_kind_equals_the_original() {
    let kind = ChangeKind::Modified;
    let copy = kind;
    assert_eq!(copy, ChangeKind::Modified);
    assert_eq!(kind, ChangeKind::Modified);
}

#[test]
fn debug_names_the_kind() {
    assert_eq!(format!("{:?}", ChangeKind::Added), "Added");
    assert_eq!(format!("{:?}", ChangeKind::Removed), "Removed");
    assert_eq!(format!("{:?}", ChangeKind::Modified), "Modified");
}
