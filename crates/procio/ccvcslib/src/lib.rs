//! ccvcslib, the Code Chi VCS library, copied from Tessera's crates/vcs at eb05b2ae2: a leaf crate that answers the
//! questions Code Chi tools ask the version control system. It holds the trait `Vcs` (methods answering its
//! questions, in neutral words) and its one implementation, `GitVcs`, whose methods each make at most three git calls
//! but `track_paths_with_kinds`, which makes four (add, the folder's prefix, the listing, the index write: the write
//! reads its paths from the top of the working copy, so it needs the prefix, and the listing takes no pathspec file),
//! bounded but for the build id's two reads and the copies and writes, which have no time limit (among them
//! `track_paths_with_kinds`' add, listing and index write; its prefix read stays bounded; `git_run` and
//! `git_run_unlimited`, over the spawn `git_run_with_input`; `uncommitted_paths` up to three: status, top level,
//! hash-object; `uncommitted_diff` up to three: rev-parse, hash-object, diff; `own_repository` and `mid_rewrite`
//! none, reading the files; `track_paths`, `track_paths_with_kinds` and `stored_contents` none when given nothing), with
//! `GitVcs`'s own git-only methods off the trait (`hooks_dir`, `release_tags`). The spawn (`git_run_with_input`,
//! `git_run` and `git_run_unlimited` over it), its environment (`git_env_sets`), its time limit (`GitLimit`,
//! `git_limit_bounds`) and its no-progress wait (`wait_bounded`, `read_child_activity`) are crate-private, so no
//! caller runs a git command of its own choosing or picks its limit. Public are the environment policy (`GitEnvPolicy`,
//! and `git_env_removed`, which applies it to a list of names) and the types the questions answer with.
//! Past the charter's 150 lines because it is the bridge of a flat crate: one declaration per file and nothing else.

mod added_lines;
mod change_kind;
mod changed_path;
mod changes;
mod changes_since;
mod child_activity;
mod dot_git_entry;
mod file_at_revision_reply;
mod file_bytes_at_revision_reply;
mod git_added_lines;
mod git_file_bytes_at_revision;
mod parse_added_lines;
mod parse_hunk_header;
mod unquote_c_path;
mod fork_path_order;
mod git_changed_between;
mod git_changes;
mod git_common_ancestor;
mod git_dirty_paths;
mod git_env_policy;
mod git_env_removed;
mod git_env_removes;
mod git_env_sets;
mod git_file_at_revision;
mod git_files;
mod git_files_at_revision;
mod git_ignore_rule_files;
mod git_ignored_folders;
mod git_is_ignored;
mod git_mid_rewrite;
mod git_nested_repositories;
mod git_own_repository;
mod git_reply;
mod git_resolve_revision;
mod git_revision;
mod git_revision_distance;
mod git_run;
mod git_run_unlimited;
mod git_run_with_input;
mod git_limit;
mod git_limit_bounds;
mod git_shared_store;
mod git_top_level;
mod git_make_working_copy_at;
mod git_tracked_entries;
mod git_copy_repository_at;
mod git_make_repository;
mod git_nested_repository_pins;
mod git_record_nested_repository;
mod git_track_paths;
mod git_track_paths_with_kinds;
mod index_record;
mod parse_index_records;
mod git_uncommitted_diff;
mod git_untracked_entries;
mod git_working_tree_diff;
mod nested_pin;
mod parse_nested_pins;
mod parse_untracked_entries;
mod parse_tracked_entries;
mod git_sibling_working_copies;
mod git_stored_contents;
mod git_tracked_changes;
mod git_uncommitted_paths;
mod git_untracked_folders;
mod git_vcs;
mod git_vcs_default;
mod git_vcs_hooks_dir;
mod git_vcs_release_tags;
mod git_vcs_vcs;
mod git_working_copy_root;
mod gitdir_target;
mod hash_ids_reply;
mod info_exclude_file;
mod is_option_like;
mod is_revision_id;
mod kind_of_mode;
mod line_range;
mod listed_entries;
mod optional_revision_reply;
mod own_repository;
mod parse_changes_status;
mod parse_name_status;
mod parse_object_batch;
mod parse_porcelain_status;
mod parse_revision_count;
mod parse_staged_entries;
mod parse_tree_listing;
mod parse_worktree_list;
mod path_content;
mod path_contents_at;
mod path_from_bytes;
mod read_child_activity;
mod read_dot_git_entry;
mod release_tags_reply;
mod reply_bytes;
mod reply_error;
mod reply_line;
mod reply_text;
mod reply_utf8_line;
mod revision;
mod revision_entry;
mod rule_files_in_order;
mod rule_files_reply;
mod sibling_working_copy;
mod staged_listing;
mod status_paths;
mod stdin_path_line;
mod top_level_line;
mod tracked_entry;
mod unhashed_content;
mod uncommitted_path;
mod vcs;
mod vcs_error;
mod vcs_error_display;
mod vcs_error_error;
mod vcs_failure;
mod vcs_failure_display;
mod vcs_failure_from_str;
mod vcs_failure_from_string;
mod revision_entry_kind;
mod revision_entry_new;
mod revision_entry_get_kind;
mod wait_bounded;
mod work_tree_state;
mod working_copy_files;
pub use added_lines::AddedLines;
pub use change_kind::ChangeKind;
pub use changed_path::ChangedPath;
pub use changes::Changes;
pub use changes_since::ChangesSince;
pub use git_env_policy::GitEnvPolicy;
pub use git_env_removed::git_env_removed;
pub use git_vcs::GitVcs;
pub use line_range::LineRange;
pub use nested_pin::NestedPin;
pub use own_repository::OwnRepository;
pub use path_content::PathContent;
pub use revision::Revision;
pub use revision_entry::RevisionEntry;
pub use revision_entry_kind::RevisionEntryKind;
pub use sibling_working_copy::SiblingWorkingCopy;
pub use tracked_entry::TrackedEntry;
pub use uncommitted_path::UncommittedPath;
pub use vcs::Vcs;
pub use vcs_error::VcsError;
pub use vcs_failure::VcsFailure;
pub use work_tree_state::WorkTreeState;
pub use working_copy_files::WorkingCopyFiles;
use child_activity::ChildActivity;
use git_env_removes::git_env_removes;
use read_child_activity::read_child_activity;
use wait_bounded::wait_bounded;
#[cfg(test)]
mod gitdir_target_tests;
#[cfg(test)]
mod test_temp_dir;
#[cfg(test)]
#[path = "git_mid_rewrite_tests.rs"]
mod git_mid_rewrite_integration;
#[cfg(test)]
#[path = "git_own_repository_tests.rs"]
mod git_own_repository_integration;
#[cfg(test)]
mod vcs_tests;
#[cfg(test)]
mod git_make_working_copy_at_tests;
#[cfg(test)]
mod parse_tracked_entries_tests;
#[cfg(test)]
mod parse_nested_pins_tests;
#[cfg(test)]
mod parse_index_records_tests;
#[cfg(test)]
mod parse_untracked_entries_tests;
#[cfg(test)]
mod git_working_tree_diff_tests;
#[cfg(test)]
mod git_record_nested_repository_tests;
#[cfg(test)]
mod git_track_paths_tests;
#[cfg(test)]
mod git_track_paths_with_kinds_tests;
#[cfg(test)]
mod git_copy_repository_at_tests;
#[cfg(test)]
mod stdin_path_line_tests;
#[cfg(test)]
mod hash_ids_reply_tests;
#[cfg(test)]
#[path = "unhashed_content_tests.rs"]
mod unhashed_content_integration;
#[cfg(test)]
mod child_activity_tests;
#[cfg(test)]
mod git_env_policy_tests;
#[cfg(test)]
mod git_changed_between_tests;
#[cfg(test)]
mod git_revision_distance_tests;
#[cfg(test)]
mod listed_entries_tests;
#[cfg(test)]
mod parse_revision_count_tests;
#[cfg(test)]
mod release_tags_reply_tests;
#[cfg(test)]
mod info_exclude_file_tests;
#[cfg(test)]
#[path = "read_dot_git_entry_tests.rs"]
mod read_dot_git_entry_integration;
#[cfg(test)]
mod rule_files_in_order_tests;
#[cfg(test)]
mod rule_files_reply_tests;
#[cfg(test)]
mod git_env_removes_tests;
#[cfg(test)]
mod git_env_sets_tests;
#[cfg(test)]
mod git_limit_bounds_tests;
#[cfg(test)]
mod git_vcs_default_tests;
#[cfg(test)]
mod is_revision_id_tests;
#[cfg(test)]
mod kind_of_mode_tests;
#[cfg(test)]
mod parse_name_status_tests;
#[cfg(test)]
mod parse_porcelain_status_tests;
#[cfg(test)]
mod parse_staged_entries_tests;
#[cfg(test)]
mod parse_worktree_list_tests;
#[cfg(test)]
mod reply_error_tests;
#[cfg(test)]
mod reply_line_tests;
#[cfg(test)]
mod reply_text_tests;
#[cfg(test)]
mod reply_utf8_line_tests;
#[cfg(test)]
mod vcs_error_display_tests;
#[cfg(test)]
mod vcs_failure_display_tests;
#[cfg(test)]
mod vcs_failure_from_str_tests;
#[cfg(test)]
mod vcs_failure_from_string_tests;
#[cfg(test)]
mod revision_entry_new_tests;
#[cfg(test)]
mod git_env_removed_tests;
#[cfg(test)]
mod is_option_like_tests;
#[cfg(test)]
mod optional_revision_reply_tests;
#[cfg(test)]
mod parse_changes_status_tests;
#[cfg(test)]
mod file_at_revision_reply_tests;
#[cfg(test)]
mod git_file_at_revision_tests;
#[cfg(test)]
mod file_bytes_at_revision_reply_tests;
#[cfg(test)]
mod git_file_bytes_at_revision_tests;
#[cfg(test)]
mod git_added_lines_tests;
#[cfg(test)]
mod parse_added_lines_tests;
#[cfg(test)]
mod parse_hunk_header_tests;
#[cfg(test)]
mod unquote_c_path_tests;
#[cfg(test)]
mod git_files_at_revision_tests;
#[cfg(test)]
mod parse_tree_listing_tests;
#[cfg(test)]
mod git_stored_contents_tests;
#[cfg(test)]
mod parse_object_batch_tests;
#[cfg(test)]
mod top_level_line_tests;
#[cfg(test)]
mod status_paths_tests;
#[cfg(test)]
mod fork_path_order_tests;
#[cfg(test)]
mod reply_bytes_tests;
#[cfg(test)]
mod path_from_bytes_tests;
#[cfg(test)]
#[path = "git_run_tests.rs"]
mod git_run_integration;
#[cfg(test)]
#[path = "wait_bounded_tests.rs"]
mod wait_bounded_integration;
#[cfg(test)]
#[path = "read_child_activity_tests.rs"]
mod read_child_activity_integration;
