//! Integration tests of `GitVcs` against real git in temp repositories (rule 11): every `Vcs` question but `own_repository` and `mid_rewrite` (file reads, tested in the library)
//! (`uncommitted_paths` hashing through stdin), including revision contents, tracked entries, file bytes and working
//! copies at a revision, build and runner reads and writes, plus `hooks_dir` and `release_tags` (`git_vcs_*`, with
//! `git_fixture` and `test_repo`). The git spawn itself is crate-private; its tests are the library's `*_integration` modules.

mod git_fixture;
mod git_vcs_build_reads;
mod git_vcs_changes;
mod git_vcs_file_at_revision;
mod git_vcs_file_bytes;
mod git_vcs_history;
mod git_vcs_listing;
mod git_vcs_release_tags;
mod git_vcs_revision_contents;
mod git_vcs_runner_reads;
mod git_vcs_runner_writes;
mod git_vcs_skip_worktree;
mod git_vcs_tracked_entries;
mod git_vcs_uncommitted_paths;
mod git_vcs_working_copy_at;
mod git_vcs_worktrees;
mod test_repo;
