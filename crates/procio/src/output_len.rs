//! `output_len`: the output's length so far, the log and the stderr log together, for the hang watch and the alive
//! line.
//!
//! No sibling unit tests: it reads real files' lengths (through `output_bytes`). It is proved through the unix
//! watch loop by the integration tests in `tests/run_logged.rs` and `tests/run_clean_stderr_log.rs`. No Linux test
//! asserts the length the traced loop reads with it: `tests/trace_linux.rs` prints no alive line.

use crate::output_bytes::output_bytes;
use crate::run_spec::RunSpec;

/// Updates `lens` from `output_bytes` on `spec.log` and `spec.stderr_log`, with `lens` as the last lengths read, and
/// returns their saturating sum.
pub(crate) fn output_len(spec: &RunSpec, lens: &mut (u64, u64)) -> u64 {
    *lens = output_bytes(&spec.log, spec.stderr_log.as_deref(), *lens);
    lens.0.saturating_add(lens.1)
}
