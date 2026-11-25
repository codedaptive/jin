use crate::{RevisionEntry, RevisionEntryKind};

#[test]
fn new_keeps_the_kind_id_and_path() {
    for kind in [
        RevisionEntryKind::File,
        RevisionEntryKind::ExecutableFile,
        RevisionEntryKind::Link,
        RevisionEntryKind::NestedRepository,
    ] {
        let entry = RevisionEntry::new(kind, "abc123", "src/a.rs");
        assert_eq!((entry.kind(), entry.id.as_str(), entry.path.as_str()), (kind, "abc123", "src/a.rs"), "{kind:?}");
    }
}
