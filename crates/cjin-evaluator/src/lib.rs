//! Files, declarations and the rows observed during a proof.
mod evaluator;
mod list_state;
mod path_state;
mod rows_from_reads;
mod set_aside;
mod source;
mod stored;
pub mod watch;
pub use evaluator::Evaluator;
use std::collections::BTreeSet;

fn has_tracked(path: &str, tracked: &BTreeSet<String>) -> bool {
    let prefix = format!("{path}/");
    tracked.contains(path) || tracked.range(prefix.clone()..).next().is_some_and(|file| file.starts_with(&prefix))
}

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
