mod became_unreadable;
mod evaluator;
mod folder_state;
mod has_tracked;
mod list_state;
mod out_state;
mod path_state;
mod real_paths;
mod real_paths_cached;
mod real_paths_clear;
mod real_paths_get;
mod real_paths_linked;
mod rows_from_reads;
mod set_aside;
mod snapshot;
mod source;
mod stored;
mod unreadable;
mod walk;
#[cfg(test)]
mod walk_tests;
pub mod watch;
pub use evaluator::Evaluator;

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
