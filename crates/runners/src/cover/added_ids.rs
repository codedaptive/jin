//! `added_ids`: the object id `git add` would store for each file a folder's read takes from disk.

use std::collections::BTreeMap;

use ccvcslib::{PathContent, UncommittedPath};

/// Each path's id as `git add` would store it (spec s8): `index`, the index's id for each tracked path, with each of
/// `uncommitted` laid over it. A changed or untracked path with an id (`PathContent::Id`, the filtered working-tree
/// bytes' id) takes it in place of any index id; one with nothing (`Missing`) or a folder (`Folder`) there has no id,
/// so its index id is removed and whatever the read finds there keys by its own content.
/// Then each `unseen` path (a bit-only skip-worktree path that git status does not look at, from `unseen_paths`)
/// loses its id: its index id would key its file by stale content, so `read_entry` streams its bytes from disk
/// instead; one whose file is deleted is not an entry, so losing its id changes nothing.
/// `uncommitted` is `None` when ccvcslib could not answer (git hashes changed paths following links, so a dangling
/// link or a link to a folder fails the whole call): then no path has git's id, since an index id alone would key a
/// changed file by its stale content, and `read_entry` keys every plain file read from disk by the blob id streamed
/// from its bytes, except a link checked out as a plain file where core.symlinks is off, which keys as that link. A
/// path that is not UTF-8 is an error naming it.
pub(crate) fn added_ids(
    mut index: BTreeMap<String, String>,
    uncommitted: Option<Vec<UncommittedPath>>,
    unseen: &[String],
) -> Result<BTreeMap<String, String>, String> {
    let Some(uncommitted) = uncommitted else {
        return Ok(BTreeMap::new());
    };
    for changed in uncommitted {
        let path = String::from_utf8(changed.path)
            .map_err(|err| format!("a changed path is not UTF-8: {:?}", String::from_utf8_lossy(err.as_bytes())))?;
        match changed.content {
            PathContent::Id(id) => index.insert(path, id),
            PathContent::Missing | PathContent::Folder => index.remove(&path),
        };
    }
    for path in unseen {
        index.remove(path);
    }
    Ok(index)
}
