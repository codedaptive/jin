use super::both_runs::both_runs;
use super::run_scratch::RunScratch;
use super::second_run_due::second_run_due;
use super::SeamError;
use receipts::{Outcome, Verdict};
use runners::cargo::cargo_compiled;
use runners::{CheckRun, LearnRun, RunToken};
use std::path::Path;

pub(crate) fn learning_run(check: &checks::Check, top: &Path) -> Result<(LearnRun, bool), SeamError> {
    let token = match RunToken::make(&runners::run_token_folder(top)) {
        Ok(token) => token,
        Err(reason) => return Ok((token_broken(reason), false)),
    };
    let (first, log) = one_run(check, top, &token)?;
    if !second_run_due(check.runner.as_deref(), &log, first.run.outcome.verdict, &first.unseen) {
        return Ok((first, false));
    }
    let (second, second_log) = one_run(check, top, &token)?;
    Ok((both_runs(first, second), cargo_compiled(&second_log)))
}

fn token_broken(reason: String) -> LearnRun {
    let outcome = Outcome { verdict: Verdict::Broken, reason, exit_code: None };
    let run = CheckRun { outcome, ..CheckRun::default() };
    LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen: Vec::new(), read_error: None }
}

fn one_run(check: &checks::Check, top: &Path, token: &RunToken) -> Result<(LearnRun, String), SeamError> {
    let scratch = RunScratch::new()
        .map_err(|e| SeamError::Broke(format!("ccjin cannot make the run's scratch folder: {e}")))?;
    let learned =
        runners::learn_check_with_token(check, top, &scratch.log, &scratch.scratch, &runners::Watch::default(), token);
    let log = std::fs::read(&scratch.log).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default();
    Ok((learned, log))
}
