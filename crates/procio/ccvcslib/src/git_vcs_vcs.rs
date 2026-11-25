//! `GitVcs`'s `Vcs` impl: each question delegated to its git function under the instance's policy.
//! Past the charter's 150 lines because it is one impl of one trait, each method one line of delegation.

use super::git_changed_between::git_changed_between;
use super::git_changes::git_changes;
use super::git_common_ancestor::git_common_ancestor;
use super::git_dirty_paths::git_dirty_paths;
use super::git_added_lines::git_added_lines;
use super::git_file_at_revision::git_file_at_revision;
use super::git_file_bytes_at_revision::git_file_bytes_at_revision;
use super::AddedLines;
use super::git_files::git_files;
use super::git_files_at_revision::git_files_at_revision;
use super::git_ignore_rule_files::git_ignore_rule_files;
use super::git_ignored_folders::git_ignored_folders;
use super::git_is_ignored::git_is_ignored;
use super::git_mid_rewrite::git_mid_rewrite;
use super::git_nested_repositories::git_nested_repositories;
use super::git_own_repository::git_own_repository;
use super::git_resolve_revision::git_resolve_revision;
use super::git_revision::git_revision;
use super::git_revision_distance::git_revision_distance;
use super::git_shared_store::git_shared_store;
use super::git_sibling_working_copies::git_sibling_working_copies;
use super::git_stored_contents::git_stored_contents;
use super::git_tracked_changes::git_tracked_changes;
use super::git_uncommitted_paths::git_uncommitted_paths;
use super::git_untracked_folders::git_untracked_folders;
use super::git_working_copy_root::git_working_copy_root;
use super::git_make_working_copy_at::git_make_working_copy_at;
use super::git_tracked_entries::git_tracked_entries;
use super::git_copy_repository_at::git_copy_repository_at;
use super::git_make_repository::git_make_repository;
use super::git_nested_repository_pins::git_nested_repository_pins;
use super::git_record_nested_repository::git_record_nested_repository;
use super::git_track_paths::git_track_paths;
use super::git_track_paths_with_kinds::git_track_paths_with_kinds;
use super::git_uncommitted_diff::git_uncommitted_diff;
use super::git_untracked_entries::git_untracked_entries;
use super::git_working_tree_diff::git_working_tree_diff;
use super::NestedPin;
use super::TrackedEntry;
use super::{
    ChangedPath, Changes, ChangesSince, GitVcs, OwnRepository, Revision, SiblingWorkingCopy,
    UncommittedPath, Vcs, VcsError, WorkingCopyFiles,
};
use super::RevisionEntry;
use super::RevisionEntryKind;
use std::path::{Path, PathBuf};

impl Vcs for GitVcs {
    /// `git_revision`; Tensile's cli asks it.
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        git_revision(self.policy, dir)
    }

    /// `git_tracked_entries`; Tensile's cli and runners ask it.
    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        git_tracked_entries(self.policy, dir)
    }

    /// `git_make_working_copy_at`; Tensile's runners ask it when they make a scratch checkout.
    fn make_working_copy_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        git_make_working_copy_at(self.policy, dir, revision, into)
    }

    /// `git_resolve_revision`; Tensile's runners, receipts and cli ask it (S-121).
    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_resolve_revision(self.policy, dir, name)
    }

    /// `git_changed_between`; No Tensile call site today (R-24.5 names the question).
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        git_changed_between(self.policy, dir, from, to)
    }

    /// `git_changes`; No Tensile call site today (S-121).
    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        git_changes(self.policy, dir, since)
    }

    /// `git_dirty_paths`; No Tensile call site today.
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_dirty_paths(self.policy, dir)
    }

    /// `git_tracked_changes`; Tensile's cli asks it (S-121).
    fn tracked_changes(&self, dir: &Path) -> Result<bool, VcsError> {
        git_tracked_changes(self.policy, dir)
    }

    /// `git_files`; Tensile's cli asks it.
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        git_files(self.policy, dir)
    }

    /// `git_is_ignored`; No Tensile call site today.
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        git_is_ignored(self.policy, dir, path)
    }

    /// `git_ignored_folders`; No Tensile call site today.
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_ignored_folders(self.policy, dir)
    }

    /// `git_ignore_rule_files`: `<git dir>/info/exclude` (when `dir` has its own `.git`), then `core.excludesFile`;
    /// No Tensile call site today.
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_ignore_rule_files(self.policy, dir)
    }

    /// `git_nested_repositories`; No Tensile call site today.
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_nested_repositories(self.policy, dir)
    }

    /// `git_own_repository`, from the file system alone; No Tensile call site today.
    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        Ok(git_own_repository(dir))
    }

    /// `git_untracked_folders`; No Tensile call site today.
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        git_untracked_folders(self.policy, dir)
    }

    /// `git_shared_store` (an answer that is not UTF-8 is Failed); No Tensile call site today.
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_shared_store(self.policy, dir)
    }

    /// `git_sibling_working_copies`; No Tensile call site today.
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        git_sibling_working_copies(self.policy, dir)
    }

    /// `git_working_copy_root` (an answer that is not UTF-8 is Failed); Tensile's cli and runners ask it.
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_working_copy_root(self.policy, dir)
    }

    /// `git_revision_distance`; No Tensile call site today.
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        git_revision_distance(self.policy, dir, a, b)
    }

    /// `git_common_ancestor`; No Tensile call site today (S-121).
    fn common_ancestor(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        git_common_ancestor(self.policy, dir, name)
    }

    /// `git_mid_rewrite`, from the file system alone; No Tensile call site today.
    fn mid_rewrite(&self, dir: &Path) -> Result<bool, VcsError> {
        Ok(git_mid_rewrite(dir))
    }

    /// `git_uncommitted_paths`; No Tensile call site today.
    fn uncommitted_paths(&self, dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        git_uncommitted_paths(self.policy, dir)
    }

    /// `git_files_at_revision`: every file, link and nested repository `revision` holds.
    fn files_at_revision(&self, dir: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        git_files_at_revision(self.policy, dir, revision)
    }

    /// `git_stored_contents`; Tensile's receipts ask it.
    fn stored_contents(&self, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        git_stored_contents(self.policy, dir, ids)
    }

    /// `git_file_at_revision`; tools' orphans reads pre-images through it (S-121).
    fn file_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<String>, VcsError> {
        git_file_at_revision(self.policy, dir, revision, path)
    }

    /// `git_file_bytes_at_revision`: the bytes of `path` at `revision` as git stores them; None when the revision has
    /// nothing there.
    fn file_bytes_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        git_file_bytes_at_revision(self.policy, dir, revision, path)
    }

    /// `git_added_lines`: the lines each file gained in the working tree against `base`.
    fn added_lines(&self, dir: &Path, base: &Revision, paths: &[String]) -> Result<Vec<AddedLines>, VcsError> {
        git_added_lines(self.policy, dir, base, paths)
    }

    /// `git_nested_repository_pins`; answers what Tensile's runners ask git for an index's nested repositories.
    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
        git_nested_repository_pins(self.policy, dir)
    }

    /// `git_uncommitted_diff`; answers what Tensile's runners ask git for tracked changes.
    fn uncommitted_diff(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        git_uncommitted_diff(self.policy, dir)
    }

    /// `git_make_repository`; no time limit; answers Tensile's runners making a sealed copy and its submodules.
    fn make_repository(&self, dir: &Path) -> Result<(), VcsError> {
        git_make_repository(self.policy, dir)
    }

    /// `git_record_nested_repository`; no time limit; answers Tensile's runners recording a submodule.
    fn record_nested_repository(&self, dir: &Path, path: &str, revision: &Revision) -> Result<(), VcsError> {
        git_record_nested_repository(self.policy, dir, path, revision)
    }

    /// `git_track_paths`; no time limit; answers Tensile's runners adding a sealed copy's files.
    fn track_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        git_track_paths(self.policy, dir, paths)
    }

    /// `git_track_paths_with_kinds`; its prefix read bounded, its add, listing and index write with no time limit;
    /// answers Tensile's runners adding a sealed copy's files with their kinds.
    fn track_paths_with_kinds(&self, dir: &Path, paths: &[(String, RevisionEntryKind)]) -> Result<(), VcsError> {
        git_track_paths_with_kinds(self.policy, dir, paths)
    }

    /// `git_copy_repository_at`; no time limit; answers Tensile's runners copying a submodule.
    fn copy_repository_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        git_copy_repository_at(self.policy, dir, revision, into)
    }

    /// `git_untracked_entries`; no time limit; answers Tensile's runners' listings and its build id's untracked files.
    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        git_untracked_entries(self.policy, dir)
    }

    /// `git_working_tree_diff`; no time limit; answers what Tensile's build id asks git for the working tree's changes.
    fn working_tree_diff(&self, dir: &Path, base: &Revision) -> Result<Vec<u8>, VcsError> {
        git_working_tree_diff(self.policy, dir, base)
    }
}
