//! `output_bytes`: how many bytes a logged run has written so far, per file, for the hang watch and the alive line.
//!
//! No sibling unit tests: it reads real files' lengths. The stderr log's length is proved by the integration tests
//! in `tests/run_clean_stderr_log.rs`; the log's length by `silent_idle_tree_is_hung_and_every_process_is_gone` and
//! `noisy_idle_process_exits_instead_of_being_hung` in `tests/run_logged.rs`.

use std::fs;
use std::path::Path;

/// The current lengths of `log` and of `stderr_log`, as `(log, stderr log)`. A file whose metadata cannot be read
/// keeps its own length from `last`, so a failed read never makes the total drop and then rise again, which the
/// hang watch would take for output. The stderr part is 0 when `stderr_log` is `None`.
pub(crate) fn output_bytes(log: &Path, stderr_log: Option<&Path>, last: (u64, u64)) -> (u64, u64) {
    let len = |path: &Path, last: u64| fs::metadata(path).map_or(last, |meta| meta.len());
    (len(log, last.0), stderr_log.map_or(0, |path| len(path, last.1)))
}
