mod change_time;
mod changed_without_change_time;
mod denied_now;
mod error_state;
mod evaluator;
mod has_tracked;
mod hashed_now;
mod kept_since;
mod list_state;
mod path_state;
mod real_paths;
mod real_paths_cached;
mod real_paths_clear;
mod real_paths_get;
mod rows_from_reads;
mod set_aside;
mod source;
mod stored;
pub mod watch;
pub use evaluator::Evaluator;

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
