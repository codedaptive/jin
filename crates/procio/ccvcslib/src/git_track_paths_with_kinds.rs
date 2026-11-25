//! `git_track_paths_with_kinds`: paths added to the index as `git_track_paths` adds them, each then recorded with the
//! mode of the kind its caller names.
//!
//! Its sibling tests cover what it answers before git runs; its parse (`parse_index_records`) has its own; what git
//! records is proved by the integration test in `tests/vcs/git_vcs_runner_writes.rs`.

use super::git_limit::GitLimit;
use super::git_run::git_run;
use super::git_run_unlimited::git_run_unlimited;
use super::git_run_with_input::git_run_with_input;
use super::git_track_paths::git_track_paths;
use super::index_record::IndexRecord;
use super::parse_index_records::parse_index_records;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, RevisionEntryKind, VcsError};
use std::collections::HashMap;
use std::path::Path;

/// Ok without running git when `paths` is empty. Otherwise four git calls in `dir`: `git_track_paths` with the
/// paths' names (relative to `dir`; its NUL refusal and `add -f` with literal pathspecs); `git rev-parse
/// --show-prefix` for `dir`'s folder within the working copy; `git ls-files -s -z` with no pathspec, which lists the
/// index entries under `dir` with paths relative to it, so they match the caller's names; then `git update-index -z
/// --index-info`, given `<mode> SP <object> TAB <prefix><name> NUL` for every path, its mode the kind's (File 100644,
/// ExecutableFile 100755, Link 120000, NestedRepository 160000) and its object the one the listing shows, whatever
/// `core.fileMode` and `core.symlinks` made `add` record. `--index-info` reads its paths from the top of the working
/// copy, not from the folder git runs in, so each name gets the prefix; and `ls-files` reads no pathspec file, so the
/// listing is the whole of `dir`'s subtree rather than only the names. Failed before the index write when a path
/// is not in the listing, when the index holds a gitlink and the kind is not NestedRepository, or when the kind is
/// NestedRepository and the index entry is not a gitlink; the add has already run, so every path stays in the index
/// as `git add` recorded it. The prefix read is bounded; the listing and the write
/// run with no time limit, as the add does. Answers what Tensile's runners ask git when they add a sealed copy's
/// files whose kinds the disk cannot show.
pub(crate) fn git_track_paths_with_kinds(
    policy: GitEnvPolicy,
    dir: &Path,
    paths: &[(String, RevisionEntryKind)],
) -> Result<(), VcsError> {
    if paths.is_empty() {
        return Ok(());
    }
    git_track_paths(policy, dir, &paths.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>())?;
    let mut prefix = reply_bytes(git_run(dir, &["rev-parse", "--show-prefix"], policy))?;
    if prefix.last() == Some(&b'\n') {
        prefix.pop();
    }
    let records = parse_index_records(&reply_bytes(git_run_unlimited(dir, &["ls-files", "-s", "-z"], policy))?)?;
    // Each path's first record; after the add every listed name is merged, so it has one.
    let mut listed: HashMap<&[u8], &IndexRecord> = HashMap::new();
    for record in &records {
        listed.entry(record.path.as_slice()).or_insert(record);
    }
    let mut input = Vec::new();
    for (name, kind) in paths {
        let record = listed
            .get(name.as_bytes())
            .ok_or_else(|| VcsError::Failed(format!("{name:?} is not in the index after it was added").into()))?;
        if (record.mode == "160000") != (*kind == RevisionEntryKind::NestedRepository) {
            return Err(VcsError::Failed(
                format!("{name:?} is recorded with mode {} and cannot be recorded as {kind:?}", record.mode).into(),
            ));
        }
        input.extend_from_slice(format!("{} {}\t", mode_of(*kind), record.object).as_bytes());
        input.extend_from_slice(&prefix);
        input.extend_from_slice(name.as_bytes());
        input.push(0);
    }
    reply_bytes(git_run_with_input(
        dir,
        &["update-index", "-z", "--index-info"],
        policy,
        Some(&input),
        GitLimit::Unlimited,
    ))
    .map(drop)
}

/// The mode git records for `kind`: the inverse of `kind_of_mode`.
fn mode_of(kind: RevisionEntryKind) -> &'static str {
    match kind {
        RevisionEntryKind::File => "100644",
        RevisionEntryKind::ExecutableFile => "100755",
        RevisionEntryKind::Link => "120000",
        RevisionEntryKind::NestedRepository => "160000",
    }
}
