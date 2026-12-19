mod became_unreadable;
mod declared_outside_rows;
mod evaluator;
mod has_tracked;
mod list_state;
mod outside_walk;
mod path_state;
mod rows_from_reads;
mod set_aside;
mod source;
mod stored;
mod unreadable;
pub mod watch;
pub use evaluator::Evaluator;

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
