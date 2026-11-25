//! `Vcs`: the questions Code Chi tools ask the version-control system.
//! Past the charter's 150 lines because the trait is one declaration: its questions cannot be split across files.

use super::{AddedLines, ChangedPath, Changes, ChangesSince, NestedPin, OwnRepository, Revision, RevisionEntry};
use super::{SiblingWorkingCopy, TrackedEntry, UncommittedPath, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

/// The questions of R-24.5 / S-98: eight questions plus questions 9 to 28, 16 left out (the
/// untracked files over the whole working copy are `files`' untracked entries asked at its top); a question may have
/// more than one method.
/// Every method runs in `dir` as given (no walk up to the nearest existing folder; `uncommitted_paths` gives its
/// paths relative to the root of `dir`'s working copy) and returns paths as the version-control system prints them,
/// not canonicalized (`working_copy_root` and `shared_store` strip exactly one trailing line feed; `shared_store`'s answer is joined onto `dir`):
/// callers keep their own walk-up and canonical step. Each method's doc names the callers that ask its question and the fork code
/// it reproduces, where there is one (paths from the repository root; `fork :N` is 4fdda779 src/extraction/index.ts:N;
/// `blast/diff.ts`, `orphans/index.ts` and `shared/git.ts` are under 4fdda779 src/extensions/queries/).
/// Git's calls are bounded (10 s stuck, 60 s in all), except the copy and write calls of questions 19, 22, 23, 24 and
/// 25, which have no time limit (the top-level read inside 19 and 25 is still bounded).
// Each method's doc opens with its question's number ("6. ..."), which markdown reads as a list item and the lint
// then wants the doc's later lines indented under it; the number is the method's question, not a list.
#[allow(clippy::doc_lazy_continuation)]
pub trait Vcs {
    /// 1. The revision checked out in `dir`'s working copy; an empty answer is Failed.
    /// Asked at crates/index/src/git_state/begin_git_index_state.rs:25; the fork's `getGitHeadSha` (fork :1657).
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError>;

    /// 1. The revision a user-given `name` refers to; None when it names none, and None without running anything
    /// for a name beginning with `-`. A system that cannot answer keeps this default, Unavailable. Asked by tool-support's
    /// `ref_exists` and `changed_files` (tools' blast; orphans will too, S-121). The fork's `refExists` (blast/diff.ts:142-145).
    fn resolve_revision(&self, _dir: &Path, _name: &str) -> Result<Option<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 2. The paths (relative to the working copy's root) that differ between `from` and `to`, which must be
    /// object ids (Failed otherwise, before anything runs). Asked by the overlay's `overlay_changes` (crates/index/src/overlay/overlay_changes.rs); R-24.5 names the question.
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError>;

    /// 2. The paths below `dir`, relative to it, changed since `since` (a revision id, else Failed, to the working
    /// tree, staged and unstaged, untracked left out; or the last revision's own, None with no parent), renames and
    /// copies as Renamed, and their zero-context patch (None when only the patch could not be read). A system that
    /// cannot answer keeps this default, Unavailable. Asked by tool-support's `changed_files` (blast; S-121).
    /// The fork's `diffFiles` and `parseNameStatus` (blast/diff.ts:215-275), its `HEAD~1...HEAD` fallback (:192).
    fn changes(&self, _dir: &Path, _since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 3. The paths below `dir`, relative to it, that differ from the checked-out revision (modified, staged,
    /// deleted, renamed from and to, unmerged, untracked), in the system's order without repeats.
    /// Asked at crates/index/src/git_state/git_changed_paths.rs:13; the fork's `gitRepoPrefix` and `collectGitStatus`
    /// (fork :1510-1523, :1718-1734).
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 3. Whether tracked content below `dir` differs from the checked-out revision, staged or not, untracked left
    /// out. A system that cannot answer keeps this default, Unavailable. Asked by tool-support's `changed_files`
    /// (blast; S-121). The fork's `workingTreeMatchesHead` (blast/diff.ts:202-205).
    fn tracked_changes(&self, _dir: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 4. The tracked files, nested repositories and untracked, not-ignored entries listed for `dir`; a skip-worktree
    /// entry whose file is missing under `dir` is left out of the tracked files.
    /// Asked at crates/source-files/src/discover/git/collect_git_files.rs:30; the fork's `collectGitFiles` listings
    /// (fork :1404, :1421, the skip-worktree drop at :1414) with its `lsFilesStaged` (fork :1338-1344).
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError>;

    /// 5. Whether the working copy `dir` is in ignores `path`; a relative `path` is taken relative to `dir`.
    /// Asked at crates/source-files/src/discover/git/is_ignored_by_enclosing_repo.rs:12; the fork's
    /// `isIgnoredByEnclosingRepo` (fork :1484-1495).
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError>;

    /// 5. The entries the working copy ignores under `dir`, relative to `dir`, the whole-`dir` entry left out: a folder
    /// ignored as a whole is one entry ending in `/`; a folder holding only ignored files is listed as `sub/` and again
    /// with its files (`sub/y.log`); an ignored file in any other folder is listed by itself. Asked at
    /// crates/source-files/src/discover/git/list_ignored_dirs.rs:11 and
    /// crates/source-files/src/discover/git/list_git_ignored_directories.rs:13; the fork's
    /// `listIgnoredDirs` and `listGitIgnoredDirectories` (fork :870-881, :605-630; the latter names its root a second
    /// time, the folder the call already runs in). Callers keep their own filtering (list_ignored_dirs keeps entries
    /// ending in `/`; list_git_ignored_directories normalizes them and appends `/`).
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 5. The ignore-rule files the fork reads for `dir`'s working copy, in reading order: first the exclude file in
    /// the store `dir`'s own store entry names (for a linked worktree that is its per-worktree folder, which git
    /// itself does not read; git reads the common store's; S-103), returned whether or not it exists, then the file
    /// the user configured outside it, a leading `~` expanded with `HOME`; empty when neither applies. A failure to
    /// read the configuration is an Err only when there is no exclude file to return. Asked at
    /// crates/source-files/src/discover/ignore/read_git_exclude_extra_patterns.rs:16, which keeps the exists check
    /// and the reading; the fork's `readGitExcludeExtraPatterns` and `expandUserPath` (fork :567-594, :554-558).
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError>;

    /// 6. The nested repositories `dir`'s working copy tracks by revision, in listing order.
    /// Asked at crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:43; the fork's
    /// `discoverEmbeddedRepoRoots` gitlink pass (fork :1196-1212).
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 6. Whether the folder holds a repository of its own, read from the folder's own entry alone: none, one of its
    /// own (distinct code to index), or another working copy of a repository stored elsewhere. A system that cannot
    /// read a folder's own entry keeps this default, Unavailable. Asked at
    /// crates/source-files/src/discover/git/classify_git_dir.rs (S-106). The fork's `classifyGitDir` (fork :903-924).
    fn own_repository(&self, _dir: &Path) -> Result<OwnRepository, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 6. The untracked, not-ignored entries under `dir`, relative to `dir`, the whole-`dir` entry left out: a wholly
    /// untracked folder is one entry ending in `/`. Asked at
    /// crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:36; the fork's `discoverEmbeddedRepoRoots`
    /// untracked pass (fork :1179-1190); the caller keeps its `/`-ending and defaults filter.
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 7. The store `dir`'s working copy shares with its siblings, joined onto `dir` when git prints it relative (an
    /// absolute one as it is), not canonicalized; NotAWorkingCopy outside one; Failed when the answer is not valid
    /// UTF-8, since such a path cannot be given back faithfully. Asked at
    /// crates/repo-state/src/worktree/common_dir_answer_of.rs:13 and crates/shared/src/git/git_common_dir.rs:13; the
    /// fork's `gitCommonDirAsync` (src/extensions/host/worktree-lifecycle/git.ts:204-207).
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 7. Every working copy sharing `dir`'s store, with the revision each has checked out.
    /// Asked at crates/repo-state/src/worktree/list_git_worktrees.rs:16; the fork's `listGitWorktrees`
    /// (src/extensions/host/worktree-lifecycle/git.ts:228-231).
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError>;

    /// 8. The root of the working copy `dir` is in, as git prints it less exactly one trailing line feed (not joined
    /// onto `dir`); Failed when the answer is not valid UTF-8, since such a path cannot be given back faithfully.
    /// Asked at
    /// crates/repo-state/src/worktree/git_worktree_root.rs:12, crates/shared/src/git/git_worktree_root.rs:12,
    /// crates/source-files/src/discover/git/git_visible_files.rs:20 and
    /// crates/index/src/hooks/block_owner_owns.rs:14; the fork's `gitWorktreeRootAsync`
    /// (src/extensions/host/worktree-lifecycle/git.ts:193-196) and `getGitVisibleFiles` (fork :1536).
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 9. How many revisions are on either side of `a` and `b` (their symmetric difference); both must be revision
    /// ids (Failed otherwise, before anything runs). Asked at
    /// crates/repo-state/src/worktree/git_commit_distance_distance.rs:12, after its walk-up at :11, which stays with
    /// the caller; the fork's `commitDistance` (src/extensions/host/worktree-lifecycle/git.ts:257-261).
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError>;

    /// 9. The nearest revision shared by `name` and the checked-out revision; None when they share none, or without
    /// running anything for a name beginning with `-`. A system that cannot answer keeps this default, Unavailable.
    /// Asked by tool-support's `changed_files` (blast; S-121). The fork's merge base (blast/diff.ts:181).
    fn common_ancestor(&self, _dir: &Path, _name: &str) -> Result<Option<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 10. Whether the working copy `dir` is in the middle of an operation that rewrites it (S-110). A system that
    /// cannot tell keeps this default, Unavailable, and callers read Unavailable as "not mid-operation". Asked at
    /// crates/watcher/src/watcher/watch_state_tick.rs (`WatchState::tick`, before each emission). No fork
    /// counterpart: the fork's watcher has no such check (Tessera's own, S-110).
    fn mid_rewrite(&self, _dir: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 11. The paths the system lists as uncommitted below `dir` (changed, staged, deleted, untracked), each as the
    /// raw bytes it printed, relative to the top level of `dir`'s working copy, with what the working tree holds
    /// there, sorted in the order the fork hashes them; repeats kept. The byte-faithful read the checkpoint dirty
    /// hash needs: tools' `read_dirty` (crates/tool-support/src/checkpoint/read_dirty.rs) asks it. A system that
    /// cannot answer keeps this default, Unavailable. The fork's `computeUncommittedHash`
    /// (src/extensions/host/fresh/checkpoint.ts:196-230) less its sha256.
    fn uncommitted_paths(&self, _dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 12. The text of `path`, relative to `dir` (unlike `uncommitted_paths`' paths, relative to the top level), at
    /// `revision`, which must be an object id (Failed otherwise, before anything runs); None when the revision has
    /// nothing there, and None without running anything for a path beginning with `-`. A path naming a folder in the
    /// revision answers the system's listing of that folder (git: `tree <name>`, a blank line, then one name per
    /// line), not a file's text. Text, not bytes: the caller
    /// searches it for whole words, and the fork decodes it as UTF-8 with invalid bytes replaced, so a binary or
    /// non-UTF-8 file is answered with U+FFFD in their place. A system that cannot
    /// answer keeps this default, Unavailable. Tools' orphans asks it for each changed file's pre-image (S-121). The
    /// fork's pre-image read (orphans/index.ts:103, with its runner shared/git.ts).
    fn file_at_revision(&self, _dir: &Path, _revision: &Revision, _path: &str) -> Result<Option<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 13. Every file, link and nested repository `revision` holds, whatever folder of the working copy `dir` is,
    /// paths from the top of the working copy, in the system's order. `revision` must be an object id (Failed
    /// otherwise, before anything runs). A system that cannot answer keeps this default, Unavailable. Answers
    /// what Tensile's receipts ask git for the files a revision holds.
    fn files_at_revision(&self, _dir: &Path, _revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 14. The bytes of the stored objects `ids` names, in that order, repeats kept. Each id must be an object id
    /// (Failed otherwise, before anything runs); no ids is an empty answer without running anything; an id with no
    /// object is Failed. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's receipts
    /// ask git for stored objects' bytes.
    fn stored_contents(&self, _dir: &Path, _ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 15. Every path the working copy tracks, whatever folder of it `dir` is, each once, relative to the top of the
    /// working copy, in the system's order, with where its file stands. A system that cannot answer keeps this
    /// default, Unavailable. Answers what Tensile asks git for the index listing.
    /// Temperare's `tracked_files` is its CheckedOut entries.
    fn tracked_entries(&self, _dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 17. The bytes of `path`, relative to `dir` (as in `file_at_revision`), at `revision`, which must be an object
    /// id (Failed otherwise, before anything runs), exactly as stored; None when the revision has nothing there,
    /// and None without running anything for a path beginning with `-`. A path naming a folder in the revision
    /// answers the bytes of the system's listing of that folder (as in `file_at_revision`), not a file's. The bytes form of `file_at_revision`. A
    /// system that cannot answer keeps this default, Unavailable. Temperare's `blob_at`.
    fn file_bytes_at_revision(
        &self,
        _dir: &Path,
        _revision: &Revision,
        _path: &str,
    ) -> Result<Option<Vec<u8>>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 18. For each tracked file whose text differs between `base` and the working tree and that still exists, the lines
    /// added, as runs in the working-tree file, sorted by path, paths relative to the top of the working copy.
    /// `base` must be an object id (Failed otherwise, before anything runs). A file with only removed lines is
    /// listed with no runs; deleted files and files shown without a text difference (binary, mode-only, new and
    /// empty) are absent. Empty `paths` covers the whole working copy; otherwise only those paths, relative to
    /// `dir`. A system that cannot answer keeps this default, Unavailable. Temperare's `added_lines`.
    fn added_lines(&self, _dir: &Path, _base: &Revision, _paths: &[String]) -> Result<Vec<AddedLines>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 19. Makes a new working copy of `dir`'s repository at `into`, which must not exist (its parent must),
    /// sharing `dir`'s stored objects instead of copying them, with `revision` checked out and not on any branch:
    /// the revision's tracked files and nothing else, nested repositories not filled in. `revision` must be an
    /// object id (Failed otherwise, before anything runs); Failed with the system's words when it cannot make the
    /// copy. Runs with no time limit: a copy of a working copy takes as long as the repository needs. A system that
    /// cannot answer keeps this default, Unavailable. Answers what Tensile's runners ask git when they make a
    /// scratch checkout.
    fn make_working_copy_at(&self, _dir: &Path, _revision: &Revision, _into: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 20. Every nested repository the index of `dir`'s working copy records, whatever folder of it `dir` is, each
    /// once, sorted by path, path from the top of the working copy, with the revision it pins (an unmerged one: the
    /// revision of its merged entry, else of its lowest stage). A system that cannot answer keeps this default,
    /// Unavailable. Answers what Tensile's runners ask git for the nested repositories a folder's index records.
    fn nested_repository_pins(&self, _dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 21. The exact bytes of the tracked diff, staged or not, of the repository checked out at `dir` against its
    /// checked-out revision, or against the empty tree when it has none; empty when nothing tracked changed. Its
    /// quoting, file modes, colour, external drivers, text conversion, rename detection, path prefixes and hunk shape
    /// are pinned against the repository's and the user's configuration; `core.abbrev` still sets the length of a text
    /// file's `index` ids, as it does in runners. A folder that is no repository is Failed, never a diff against the
    /// empty tree. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's runners ask
    /// git for a repository's tracked changes.
    fn uncommitted_diff(&self, _dir: &Path) -> Result<Vec<u8>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 22. Makes an empty repository in the existing folder `dir`. Runs with no time limit: a write of a working copy
    /// takes as long as the repository needs. A system that cannot answer keeps this default, Unavailable. Answers
    /// what Tensile's runners ask git when they make a sealed copy and each of its submodules.
    fn make_repository(&self, _dir: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 23. Records in `dir`'s index a nested repository at `path` (relative to `dir`, not empty) pinned at
    /// `revision`, which must be an object id, without needing its folder; Failed before anything runs otherwise.
    /// Runs with no time limit: a write of a working copy takes as long as the repository needs. A system that
    /// cannot answer keeps this default, Unavailable. Answers what Tensile's runners ask git when they record a
    /// submodule in a sealed copy.
    fn record_nested_repository(&self, _dir: &Path, _path: &str, _revision: &Revision) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 24. Adds each of `paths` (relative to `dir`) to the index as a literal name, ignore rules overridden; no paths
    /// is Ok without running anything, and a path holding NUL is Failed before anything runs. Runs with no time
    /// limit: a write of a working copy takes as long as the repository needs. A system that cannot answer keeps
    /// this default, Unavailable. Answers what Tensile's runners ask git when they add a sealed copy's files.
    fn track_paths(&self, _dir: &Path, _paths: &[String]) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 25. Makes a new repository at `into`, which must not exist (its parent must), with its own copy of the stored
    /// objects of `dir`'s repository, so nothing done in `into` reaches `dir`, and `revision` checked out and not on
    /// any branch. Refused before anything runs as `make_working_copy_at` refuses; Failed with the system's words when
    /// it cannot make the copy. Runs with no time limit: a copy of a working copy takes as long as the repository
    /// needs. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's runners ask git
    /// when they copy a submodule.
    fn copy_repository_at(&self, _dir: &Path, _revision: &Revision, _into: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 26. The untracked, not-ignored paths under `dir`, relative to `dir`, in the system's order: a nested
    /// repository is one entry ending in `/`; a path that is not UTF-8 is Failed (not `files(dir).untracked`, which
    /// decodes paths lossily, while this answer is byte-faithful as runners' listing is). A system that cannot
    /// answer keeps this default, Unavailable. Answers what Tensile's runners ask git for a repository's untracked
    /// paths and, with `tracked_entries`, for the listing of a folder.
    fn untracked_paths(&self, _dir: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 27. The untracked, not-ignored entries under `dir`, relative to `dir`, in the system's order: a nested
    /// repository is one entry ending in `/`. The same listing as `untracked_paths`, but each name is kept as the
    /// system printed it where `untracked_paths` is Failed on a name that is not UTF-8; off unix such a name is
    /// Failed here too. Never decoded lossily, unlike `files(dir).untracked`. A caller that needs text and a failure
    /// on a non-UTF-8 name asks `untracked_paths`. A system that cannot answer keeps this default, Unavailable.
    /// Answers what Tensile's build id asks for the untracked files it hashes.
    fn untracked_entries(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 28. The exact bytes of the system's plain diff of the working tree (staged and unstaged tracked changes,
    /// untracked left out) against `base`, which must be an object id (Failed otherwise, before anything runs);
    /// external diff tools off, binary changes included; empty when nothing differs. A caller holding a name resolves
    /// it first (`revision` for the checked-out one, `resolve_revision` for a name). A system that cannot answer
    /// keeps this default, Unavailable. Answers what Tensile's build id asks git for the working tree's changes.
    fn working_tree_diff(&self, _dir: &Path, _base: &Revision) -> Result<Vec<u8>, VcsError> {
        Err(VcsError::Unavailable)
    }
}
