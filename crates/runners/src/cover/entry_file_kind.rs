//! `entry_file_kind`: the kind `git add` would record for a plain file on disk, and the disk exec bit offered for it.

use ccvcslib::{FileKindSettings, RevisionEntryKind};

use super::exec_bit_git_reads::exec_bit_git_reads;

/// The kind `git add` would record for a plain file on disk whose index kind is `kind` (`None` when untracked), under
/// `settings`, the folder's git settings, with the disk exec bit to offer `file_content` given `disk`, the bit as the
/// disk keeps it. Where core.symlinks is off, a file whose index kind is a link keys as that link by its bytes
/// (`file_content` ignores any id): it stays `Link`, and as a link takes its kind from the index alone, the disk's
/// exec bit is not offered for it (`None`). Where core.symlinks is on, `git add` records the disk file as a plain file
/// over the link: `File`, 100644, or 100755 where core.fileMode is on and the disk file is executable. Any other kind
/// is unchanged, and a file that is not a link is offered the bit `exec_bit_git_reads` gives.
pub(crate) fn entry_file_kind(
    kind: Option<RevisionEntryKind>,
    settings: FileKindSettings,
    disk: Option<bool>,
) -> (Option<RevisionEntryKind>, Option<bool>) {
    match kind {
        Some(RevisionEntryKind::Link) if !settings.symlinks => (kind, None),
        Some(RevisionEntryKind::Link) => (Some(RevisionEntryKind::File), exec_bit_git_reads(settings.file_mode, disk)),
        _ => (kind, exec_bit_git_reads(settings.file_mode, disk)),
    }
}
