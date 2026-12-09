//! `file_content`: a plain file on disk as the entry it keys as.

use ccvcslib::RevisionEntryKind;
use receipts::EntryContent;

/// The entry a plain file keys as. `on_disk` is its exec bit when the disk keeps one and git reads it (`None` off unix
/// or where core.fileMode is off, and `None` from `read_entry` for an index link where core.symlinks is off, whose
/// kind comes from the index alone) and `kind` its index kind (`None` when untracked). The disk answers when `on_disk`
/// is given: a file keys as a file by its own exec bit, whatever the index says. Otherwise the index kind does:
/// `ExecutableFile` is an executable file, `Link` (a link checked out as a plain file holding its target) is that link
/// with the bytes as its target exactly as git wrote them, and any other kind, or none, is a file that is not
/// executable. That includes the `Folder` kind: the index listings never give it, and should one, the disk holds a
/// plain file here, which keys as one as a nested repository's kind over a plain file does. `id` is the object id
/// `git add` would store for the bytes: a file with one keys by it (`EntryContent::file_with_id`, with no bytes), a
/// file without one by its bytes, and a link ignores it. `bytes` gives the file's bytes and is called only when the
/// entry holds them (a file with no `id`, or a link), so a file keyed by its id is never read; its error is returned
/// as the error. A `Link` whose bytes are not UTF-8 is an error.
pub(crate) fn file_content(
    bytes: impl FnOnce() -> Result<Vec<u8>, String>,
    on_disk: Option<bool>,
    kind: Option<RevisionEntryKind>,
    id: Option<String>,
) -> Result<EntryContent, String> {
    let executable = match (on_disk, kind) {
        (Some(executable), _) => executable,
        (None, Some(RevisionEntryKind::Link)) => {
            return String::from_utf8(bytes()?)
                .map(|target| EntryContent::Link { target })
                .map_err(|_| "its link target is not UTF-8".to_owned());
        }
        (None, Some(RevisionEntryKind::ExecutableFile)) => true,
        (None, Some(RevisionEntryKind::File | RevisionEntryKind::NestedRepository | RevisionEntryKind::Folder))
        | (None, None) => false,
    };
    match id {
        Some(id) => Ok(EntryContent::file_with_id(executable, Vec::new(), id)),
        None => Ok(EntryContent::file(executable, bytes()?)),
    }
}
