use crate::{RevisionEntry, RevisionEntryKind};

#[test]
fn kind_reads_the_mode_and_falls_back_to_file() {
    let rows = [
        ("100644", RevisionEntryKind::File),
        ("100755", RevisionEntryKind::ExecutableFile),
        ("120000", RevisionEntryKind::Link),
        ("160000", RevisionEntryKind::NestedRepository),
        ("040000", RevisionEntryKind::File),
        ("100664", RevisionEntryKind::File),
        ("", RevisionEntryKind::File),
        ("abc", RevisionEntryKind::File),
    ];
    for (mode, expected) in rows {
        let entry = RevisionEntry { mode: mode.into(), id: "abc123".into(), path: "a".into() };
        assert_eq!(entry.kind(), expected, "{mode:?}");
    }
    for kind in [
        RevisionEntryKind::File,
        RevisionEntryKind::ExecutableFile,
        RevisionEntryKind::Link,
        RevisionEntryKind::NestedRepository,
    ] {
        assert_eq!(RevisionEntry::new(kind, "abc123", "a").kind(), kind, "{kind:?}");
    }
}
