//! `kind_of_mode`: the kind of entry a git mode names, the mapping the tree and tracked-entry listings use.

use super::RevisionEntryKind;

/// The kind `mode` names: 100644 File, 100755 ExecutableFile, 120000 Link, 160000 NestedRepository. Any other mode
/// is None: git writes only these four modes, so its listings print them for every entry git wrote; a tree or
/// index another tool wrote can hold another mode, and this gives None for it.
pub(crate) fn kind_of_mode(mode: &str) -> Option<RevisionEntryKind> {
    match mode {
        "100644" => Some(RevisionEntryKind::File),
        "100755" => Some(RevisionEntryKind::ExecutableFile),
        "120000" => Some(RevisionEntryKind::Link),
        "160000" => Some(RevisionEntryKind::NestedRepository),
        _ => None,
    }
}
