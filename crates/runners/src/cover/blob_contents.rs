//! `blob_contents`: stored entries of a commit or the index by the content they key as.
//!
//! It starts git, so it has no unit tests; tests/run_check/left_out_key.rs and tests/run_check/jj_left_out_key.rs
//! prove it on unix.

use std::collections::BTreeMap;
use std::path::Path;

use ccvcslib::{GitVcs, RevisionEntryKind, Vcs};
use receipts::EntryContent;

use super::file_content::file_content;

/// Each of `entries` (a path, its kind and the object id the commit or index holds for it) by the content it keys as. A
/// nested repository keys by the commit its id names, with no changes, as receipts' reader of a commit's tree keys a
/// gitlink. Every other entry's blob is read in one `stored_contents` call (none when there is no blob to read) and
/// maps through `file_content` with no disk exec bit and the entry's id, which is exactly what `git add` stored for
/// those bytes: a File, an ExecutableFile and a Link key as receipts' `content_from_tree` keys a commit's tree entry,
/// so a path the folder leaves out gives the entry a full checkout would. A git read that fails, or a link whose target
/// is not UTF-8, is an error.
pub(crate) fn blob_contents(
    repo_root: &Path,
    entries: &[(String, RevisionEntryKind, String)],
) -> Result<BTreeMap<String, EntryContent>, String> {
    let (links, blobs): (Vec<_>, Vec<_>) =
        entries.iter().partition(|(_, kind, _)| *kind == RevisionEntryKind::NestedRepository);
    let mut contents: BTreeMap<String, EntryContent> = links
        .into_iter()
        .map(|(path, _, id)| (path.clone(), EntryContent::Submodule { commit: id.clone(), uncommitted: Vec::new() }))
        .collect();
    if blobs.is_empty() {
        return Ok(contents);
    }
    let ids: Vec<String> = blobs.iter().map(|(_, _, id)| id.clone()).collect();
    let bytes = GitVcs::default()
        .stored_contents(repo_root, &ids)
        .map_err(|err| format!("could not read the stored blobs: {err}"))?;
    for ((path, kind, id), bytes) in blobs.into_iter().zip(bytes) {
        let content =
            file_content(bytes, None, Some(*kind), Some(id.clone())).map_err(|err| format!("{path}: {err}"))?;
        contents.insert(path.clone(), content);
    }
    Ok(contents)
}
