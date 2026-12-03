use std::path::Path;

use ccvcslib::{GitVcs, Revision, RevisionEntry, RevisionEntryKind, Vcs};
use checks::CheckFile;

use super::{CommitFiles, CommitFilesError};

/// The check files of commit `rev` in the repository at `repo`, read from git alone: `rev` is resolved once, the
/// commit's tree is listed once, and the check files' blobs are read by one `stored_contents` question. A check file
/// is a `jin.toml` at any depth that is not a gitlink. `rev` naming no commit is `CommitFilesError::NoSuchCommit`
/// with `rev` as given; git failing at any step is `CommitFilesError::Git`.
pub fn commit_check_files(repo: &Path, rev: &str) -> Result<CommitFiles, CommitFilesError> {
    let vcs = GitVcs::default();
    let Revision(commit) = vcs
        .resolve_revision(repo, rev)
        .map_err(CommitFilesError::Git)?
        .ok_or_else(|| CommitFilesError::NoSuchCommit(rev.to_owned()))?;
    let listed = vcs.files_at_revision(repo, &Revision(commit.clone())).map_err(CommitFilesError::Git)?;
    let mut chosen: Vec<&RevisionEntry> = listed
        .iter()
        .filter(|entry| entry.kind() != RevisionEntryKind::NestedRepository && is_check_file(&entry.path))
        .collect();
    chosen.sort_by(|a, b| a.path.cmp(&b.path));
    let ids: Vec<String> = chosen.iter().map(|entry| entry.id.clone()).collect();
    let blobs = vcs.stored_contents(repo, &ids).map_err(CommitFilesError::Git)?;
    let check_files = chosen
        .into_iter()
        .zip(blobs)
        .map(|(entry, bytes)| CheckFile { path: entry.path.clone(), text: String::from_utf8_lossy(&bytes).into_owned() })
        .collect();
    Ok(CommitFiles { commit, listed, check_files })
}

fn is_check_file(path: &str) -> bool {
    path.rsplit('/').next() == Some("jin.toml")
}
