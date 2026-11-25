use crate::{RevisionEntry, RevisionEntryKind};

#[test]
fn unit_k1_each_listed_mode_names_its_kind_and_any_other_none() {
    let rows = [
        ("100644", Some(RevisionEntryKind::File)),
        ("100755", Some(RevisionEntryKind::ExecutableFile)),
        ("120000", Some(RevisionEntryKind::Link)),
        ("160000", Some(RevisionEntryKind::NestedRepository)),
        ("040000", None),
        ("100664", None),
        ("", None),
        ("abc", None),
    ];
    for (mode, kind) in rows {
        let entry = RevisionEntry { mode: mode.into(), id: "0".repeat(40), path: "a/b".into() };
        assert_eq!(RevisionEntryKind::of(&entry), kind, "mode {mode:?}");
    }
}
