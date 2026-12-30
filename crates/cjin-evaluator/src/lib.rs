mod absent_changed;
mod add_inside_read;
mod add_read;
mod change_time;
mod changed_since;
mod changed_without_change_time;
mod child_rel;
mod declared_name;
mod denied_now;
mod entry_forms;
mod error_state;
mod evaluator;
mod evaluator_new;
mod evaluator_set_up;
mod explain;
mod folder_entries;
mod folder_hash;
mod folder_rows;
mod git_view;
mod git_view_names;
mod git_view_new;
mod has_tracked;
mod hashed_now;
mod in_repo;
mod is_noise;
mod kept_since;
mod list_rows;
mod list_state;
mod lookup_key;
mod made_path;
#[cfg(test)]
mod made_path_tests;
mod missing;
mod name_text;
mod names_changed;
mod names_now;
mod once_each;
mod outside_names;
mod outside_row;
mod outside_walk;
mod own_names;
#[cfg(test)]
mod own_names_tests;
mod passes_over;
mod path_passed_over;
mod path_state;
mod reached;
mod real_paths;
mod real_paths_cached;
mod real_paths_clear;
mod real_paths_get;
mod resolved;
mod set_aside;
mod setup_fault;
mod source;
mod stored;
mod walk_outside;
pub mod watch;
mod watch_aliases;
#[cfg(test)]
mod watch_aliases_tests;
mod watch_roots;
pub use evaluator::Evaluator;
pub use watch_aliases::WatchAliases;
pub use git_view::RepositoryGitView;
pub use setup_fault::SetupFault;

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
