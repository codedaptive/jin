use crate::{RevisionEntry, RevisionEntryKind};

#[test]
fn new_fills_the_mode_from_the_kind() {
    let rows = [
        (RevisionEntryKind::File, "100644"),
        (RevisionEntryKind::ExecutableFile, "100755"),
        (RevisionEntryKind::Link, "120000"),
        (RevisionEntryKind::NestedRepository, "160000"),
    ];
    for (kind, mode) in rows {
        let expected = RevisionEntry { mode: mode.into(), id: "abc123".into(), path: "src/a.rs".into() };
        assert_eq!(RevisionEntry::new(kind, "abc123", "src/a.rs"), expected, "{kind:?}");
    }
}
