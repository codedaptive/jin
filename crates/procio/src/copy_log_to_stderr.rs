//! `copy_log_to_stderr`: copy what a run's log gained since an offset onto stderr, for the pass-through of a logged
//! run. Plain std, nothing Unix-only, so the Windows logged run will use it as it is.
//!
//! Its sibling's integration test covers a log that cannot be opened. The copy of a real log onto the real stderr is
//! proved by the integration test `logged_output_passes_through_to_stderr_when_enabled` in `tests/run_logged.rs`.

use std::fs::File;
use std::io;
use std::path::Path;

use crate::copy_new_output::copy_new_output;

/// Copies `log` from offset `from` to its end onto stderr and returns the offset after it. A log that cannot be
/// opened copies nothing and returns `from`, so the next call tries again from the same place.
pub(crate) fn copy_log_to_stderr(log: &Path, from: u64) -> u64 {
    File::open(log).map_or(from, |mut file| copy_new_output(&mut file, from, &mut io::stderr()))
}
