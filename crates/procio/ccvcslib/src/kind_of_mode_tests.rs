use crate::kind_of_mode::kind_of_mode;
use crate::RevisionEntryKind;

#[test]
fn kind_of_mode_names_the_four_modes_and_nothing_else() {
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
        assert_eq!(kind_of_mode(mode), kind, "mode {mode:?}");
    }
}
