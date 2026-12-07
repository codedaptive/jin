//! `blob_contents`: stored entries of a commit or the index by the content they key as.
//!
//! It starts git, so it has no unit tests; tests/run_check/left_out_key.rs, tests/run_check/jj_left_out_key.rs and
//! tests/run_check/folder_read.rs prove it on unix.

use std::collections::BTreeMap;
use std::path::Path;

use ccvcslib::{GitVcs, RevisionEntryKind, Vcs};
use receipts::EntryContent;

use super::file_content::file_content;
use super::keeps_bytes::keeps_bytes;

/// Each of `entries` (a path, its kind and the object id the commit or index holds for it) by the content it keys as.
/// A nested repository keys by the commit its id names, with no changes, as receipts' reader of a commit's tree keys a
/// gitlink. A File or an ExecutableFile keys by its id through `file_content` with no disk exec bit and no bytes: the
/// id is exactly what `git add` stored for them, so their blobs are not read, except a `Cargo.toml` (`keeps_bytes`),
/// which keys by its id and holds its blob's bytes too. A Link's blob is its target. The links' and the `Cargo.toml`s'
/// blobs are read in one `stored_contents` call, and git does not run when there is none. Each keys as receipts'
/// `content_from_tree` keys a commit's tree entry, so a path the folder leaves out gives the entry a full checkout
/// would. A git read that fails, or a link whose target is not UTF-8, is an error.
pub(crate) fn blob_contents(
    repo_root: &Path,
    entries: &[(String, RevisionEntryKind, String)],
) -> Result<BTreeMap<String, EntryContent>, String> {
    let mut contents = BTreeMap::new();
    let mut reads = Vec::new();
    for (path, kind, id) in entries {
        let content = match kind {
            RevisionEntryKind::NestedRepository => {
                EntryContent::Submodule { commit: id.clone(), uncommitted: Vec::new() }
            }
            RevisionEntryKind::Link => {
                reads.push((path, *kind, id));
                continue;
            }
            RevisionEntryKind::File | RevisionEntryKind::ExecutableFile if keeps_bytes(path) => {
                reads.push((path, *kind, id));
                continue;
            }
            _ => file_content(|| Err("a stored file keys by its id".to_owned()), None, Some(*kind), Some(id.clone()))
                .map_err(|err| format!("{path}: {err}"))?,
        };
        contents.insert(path.clone(), content);
    }
    if reads.is_empty() {
        return Ok(contents);
    }
    let ids: Vec<String> = reads.iter().map(|(_, _, id)| (*id).clone()).collect();
    let blobs = GitVcs::default()
        .stored_contents(repo_root, &ids)
        .map_err(|err| format!("could not read the stored blobs: {err}"))?;
    for ((path, kind, id), bytes) in reads.into_iter().zip(blobs) {
        let content = match kind {
            RevisionEntryKind::Link => file_content(|| Ok(bytes), None, Some(kind), Some(id.clone()))
                .map_err(|err| format!("{path}: {err}"))?,
            _ => EntryContent::file_with_id(kind == RevisionEntryKind::ExecutableFile, bytes, id.clone()),
        };
        contents.insert(path.clone(), content);
    }
    Ok(contents)
}
