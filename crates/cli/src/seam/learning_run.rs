//! learning_run: a check's learning runs as `ccjin learn` and `ccjin init` make them (spec s4, s8).
//! No sibling unit test: it starts programs. The ZIT integration::learn_verb_tests proves it; its decisions are
//! `second_run_due`'s, `both_runs`' and runners' `cargo_compiled`'s, each with its own tests.
use super::both_runs::both_runs;
use super::run_scratch::RunScratch;
use super::second_run_due::second_run_due;
use super::SeamError;
use runners::cargo::cargo_compiled;
use std::path::Path;

/// `check` run whole under the tracer from `top`, the repository's top (`runners::learn_check`), and made once more at
/// once when `second_run_due` says so (spec s8: on macOS, a cargo build whose first run compiled and linked through a
/// program under the protected folders). With a second run, the answer is both runs as one (`both_runs`) and whether
/// the second compiled again (runners' `cargo_compiled` on its output); with one, the run and `false`. Each run's log
/// and scratch are in a folder of their own outside the repository, read and removed after the run; one that cannot
/// be made is `SeamError::Broke`.
pub(crate) fn learning_run(check: &checks::Check, top: &Path) -> Result<(runners::LearnRun, bool), SeamError> {
    let (first, log) = one_run(check, top)?;
    if !second_run_due(check.runner.as_deref(), &log, first.run.outcome.verdict, &first.unseen) {
        return Ok((first, false));
    }
    let (second, second_log) = one_run(check, top)?;
    Ok((both_runs(first, second), cargo_compiled(&second_log)))
}

/// One learning run of `check` in a fresh scratch folder, and its output as text (lossy UTF-8; a log that cannot be
/// read is empty text).
fn one_run(check: &checks::Check, top: &Path) -> Result<(runners::LearnRun, String), SeamError> {
    let scratch = RunScratch::new()
        .map_err(|e| SeamError::Broke(format!("ccjin cannot make the run's scratch folder: {e}")))?;
    let learned = runners::learn_check(check, top, &scratch.log, &scratch.scratch, &runners::Watch::default());
    let log = std::fs::read(&scratch.log).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default();
    Ok((learned, log))
}
