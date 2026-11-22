//! `reproduce`: a check run again at a named commit in a clean checkout (spec s14).
//!
//! No sibling unit tests: it runs git and the check (through `checkout_at` and `run_check_with`), and removes real
//! folders, which a unit test may not. Its pure part `reproduce_env` has its own; it is proved by
//! `tests/run_check/reproduce.rs`.

use std::path::Path;

use checks::Check;
use procio::CleanRun;

use super::checkout_at::checkout_at;
use super::not_run::not_run;
use super::reproduce_env::reproduce_env;
use crate::run::{run_check_with, CheckRun, RunOptions, Watch};

/// Runs `check` at `commit` of the repository at `repo_root` in a clean checkout made in a new folder under
/// `scratch`, its whole output logged to `log`, watched as `watch` says and stopped at the check's limit, and gives
/// the run as `run_check` does.
///
/// The clean checkout is a `git clone --shared` of `repo_root` (its objects borrowed from the source repository
/// through alternates for the run's length) with the commit checked out: that commit's tracked files only, so nothing
/// untracked, ignored or uncommitted in the working folder reaches the run. Submodules are not initialised (that
/// could reach the network), so a cover holding a submodule sees it not checked out. The program keeps only the
/// variables `reproduce_env` lists, and gets a scratch home from procio (`HOME`, the `XDG_*` homes, `TMPDIR`).
///
/// The log is the caller's and stays. The folder made under `scratch` is removed whatever the outcome, and with it
/// any JUnit results file the run wrote in the checkout, so `results_file` is always `None`; the entries read from it
/// are kept. A commit that is empty, starts with `-` or holds whitespace or a control character, one the repository
/// does not have, or a checkout that cannot be made is `broken` with the reason, and nothing runs (`report` `None`).
/// Never `proven` without a run.
pub fn reproduce(check: &Check, repo_root: &Path, commit: &str, log: &Path, scratch: &Path, watch: &Watch) -> CheckRun {
    let made = match checkout_at(repo_root, commit, scratch) {
        Ok(made) => made,
        Err(reason) => return not_run(reason),
    };
    let clean = CleanRun { keep_env: Some(reproduce_env()), scratch_home: true };
    let run = run_check_with(
        check,
        &made.checkout,
        log,
        &made.root.join("scratch"),
        watch,
        &RunOptions::default(),
        &|spec| procio::run_clean(spec, &clean),
    );
    drop(made);
    CheckRun { results_file: None, ..run }
}
