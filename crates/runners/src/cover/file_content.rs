//! `file_content`: a plain file on disk as the entry it keys as.

use ccvcslib::RevisionEntryKind;
use receipts::EntryContent;

/// The entry a plain file with `bytes` keys as. `on_disk` is its exec bit as the disk keeps it (`None` where the disk
/// keeps none, off unix) and `kind` its index kind (`None` when untracked). The disk answers when it can: a file
/// keys as a file by its own exec bit, whatever the index says. Otherwise the index kind does: `ExecutableFile` is
/// an executable file, `Link` (a link checked out as a plain file holding its target) is that link with the bytes as
/// its target exactly as git wrote them, and any other kind, or none, is a file that is not executable. That includes
/// the `Folder` kind: the index listings never give it, and should one, the disk holds a plain file here, which keys
/// as one as a nested repository's kind over a plain file does. `id` is the object id `git add` would store for the
/// bytes: a file with one keys by it (`EntryContent::file_with_id`), a file without one by its bytes, and a link
/// ignores it. A `Link` whose bytes are not UTF-8 is an error.
pub(crate) fn file_content(
    bytes: Vec<u8>,
    on_disk: Option<bool>,
    kind: Option<RevisionEntryKind>,
    id: Option<String>,
) -> Result<EntryContent, String> {
    let file = |executable: bool, bytes: Vec<u8>| match id {
        Some(id) => EntryContent::file_with_id(executable, bytes, id),
        None => EntryContent::file(executable, bytes),
    };
    if let Some(executable) = on_disk {
        return Ok(file(executable, bytes));
    }
    match kind {
        Some(RevisionEntryKind::ExecutableFile) => Ok(file(true, bytes)),
        Some(RevisionEntryKind::Link) => String::from_utf8(bytes)
            .map(|target| EntryContent::Link { target })
            .map_err(|_| "its link target is not UTF-8".to_owned()),
        Some(RevisionEntryKind::File | RevisionEntryKind::NestedRepository | RevisionEntryKind::Folder) | None => {
            Ok(file(false, bytes))
        }
    }
}
