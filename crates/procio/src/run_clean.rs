//! `run_clean`: a logged run with an allowed list of inherited variables and a scratch home (spec s14). The run
//! itself is `run_clean_watched`, given `watch_run` to watch the program.
//!
//! No sibling unit tests: it starts a real program and makes and removes real folders, which a unit test may not.
//! Its pure parts (`kept_env`, `scratch_env`, `command_for`) have their own; it is proved by the integration tests
//! in `tests/run_clean_env.rs`, `tests/run_clean_home.rs` and `tests/run_clean_stderr_log.rs`, which run on Windows
//! too.

use crate::clean_run::CleanRun;
use crate::run_clean_watched::run_clean_watched;
use crate::run_report::RunReport;
use crate::watch_run::watch_run;
use crate::RunSpec;

/// Runs `spec` as [`run_logged`](crate::run_logged) does (the log, the hang watch, the limit, the tree stop, the
/// report), with the environment `clean` asks for. The program's environment is built in this order: the inherited
/// variables on `clean.keep_env` (all of them when it is `None`; on Windows names match ignoring ASCII case), then the
/// scratch-home variables (`HOME`, the `XDG_*` homes and `TMPDIR`, and on Windows `USERPROFILE` and the other
/// profile variables, see `scratch_env`) when `clean.scratch_home` is set, then `cmd.env_remove`, then `cmd.env`;
/// a later step wins over an earlier one.
///
/// The scratch home is made before the program starts; one that cannot be made is `CouldNotStart` naming the error,
/// and nothing runs. It is removed when the run returns, whatever the outcome: `watch_run` has already stopped the
/// tree by then (on unix all but leftovers it could not find, see its doc; on Windows the whole job), so nothing of
/// the run should still write there.
/// A home that cannot be removed is named in one line on stderr and the run's report is still returned.
/// The log and the stderr log are the caller's paths, never inside the scratch home, so the evidence outlives the
/// cleanup.
pub fn run_clean(spec: &RunSpec, clean: &CleanRun) -> RunReport {
    run_clean_watched(spec, clean, watch_run)
}
