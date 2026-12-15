//! Files, declarations and the rows observed during a proof.
mod evaluator;
mod list_state;
mod path_state;
mod rows_from_reads;
mod source;
mod python;
mod version_of;
pub mod watch;
pub use evaluator::Evaluator;

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
