//! `run_check_with`: one run of a declared check, start to outcome (spec s8, s9, s10, s11), with the program started
//! by the caller's `start`: it runs the `RunSpec` built here. Each caller passes its own `start`, `package` and
//! `rerun`: `run_check_and_versions_with` no package; measure's `run_measure_with` what its own callers give (none,
//! or the one paired with measure's before read); learn's `learn_check` the package of its own before read, starting
//! the program under `procio::run_traced`, with `rerun` false.
//!
//! No sibling unit tests: it starts real programs and moves real files, which a unit test may not. Its decisions are
//! its pure parts' (`reader_for`, `run_command`, `missing_tool`, `unfound_tool`, `outcome_verdict`, `broken_line`,
//! `exited_verdict`, `cannot_execute`, `stood_still`, `narrows`, `missing_for`, and the rerun's `rerun_names` and
//! `merge_rerun`), each with its own tests; it is proved by `tests/run_check`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use checks::Check;
use procio::{Outcome as ProcOutcome, RunReport, RunSpec};
use receipts::Verdict;

use super::before_and_package::before_and_package;
use super::{broken::broken, broken_line::broken_line};
use super::missing_for::missing_for;
use super::missing_tool::missing_tool;
use super::move_results_aside::move_results_aside;
use super::narrows::narrows;
use super::{not_available::not_available, not_started::not_started};
use super::outcome_verdict::outcome_verdict;
use super::read_exited::read_exited;
use super::reader::Reader;
use super::reader_for::reader_for;
use super::rerun_failed::rerun_failed;
use super::results_path::results_path;
use super::run_command::run_command;
use super::stood_still::stood_still;
use super::unfound_tool::unfound_tool;
use super::{hash_after::hash_after, inside_repo::inside_repo, repo_roots::repo_roots, CheckRun, RunOptions, Watch};
use crate::{sealed::write_sealed_copy, text::RunLog};

/// Runs `check` from its file's folder, its whole output logged to `log`, stopped as hung after the check's `idle_secs`
/// of no output with its whole process tree idle, watched with the tick, grace, alive line and pass-through `watch`
/// gives, and stopped at the check's limit, and gives its outcome, test entries, whether a `command` check's tests went
/// uncounted, procio's report, the covered-code hash before and after the run, the tests of `options.last_tests` that
/// did not run, where the results file it read is, and where an earlier results file was moved into the store. The
/// program is started by `start`, given the `RunSpec` built for the run; its report is the first run's.
///
/// `repo_root` must be the repository's top folder: the covered code's paths are relative to it. The covered code is
/// `options.before`, or read from `repo_root` first; the package paths are `package` when given, else resolved from
/// the before read. Nothing is started, and the report is `None`, at the first of: the covered code or its package
/// paths cannot be read (`broken`); Jin has no runner for the check (`not available`, naming the runner); a sealed
/// run's copy cannot be made, as when a submodule or nested repository has uncommitted changes (`broken`); a tool the
/// run needs is not found (`unfound_tool`: `broken` for a program in the repository that is missing or
/// cannot be executed, else `not available`, naming the tool); a JUnit check names no results file or an earlier one
/// cannot be moved out of the way (`broken`). `code_before` is set in all but the first.
///
/// With `options.sealed` the run happens in a copy under `scratch` of every entry git sees, as read for the before hash
/// (a clean checked-out submodule or nested repository cloned at its commit, a nested repository with no commit as an
/// empty one, a declared submodule not checked out as its pin and any folder), removed when the run is done; a JUnit
/// results file it read is moved into `scratch` as `results-from-sealed-<name>` first (a move that fails leaves the
/// outcome as it is and `results_file` `None`, and the file goes with the copy); an earlier results file in the copy is
/// moved into `scratch` as `before-run-<name>` before the run, leaving the repository's own where it is. Otherwise it
/// happens in `repo_root`, and an earlier results file there is moved into `repo_root`'s store, under
/// `.jin/moved-results/`, before the run. `options.names` narrows a check whose runner has a named-set command to those
/// tests; when it cannot (`narrows` gives false), the check runs whole. A run that exits is read by `read_exited` from
/// `log` and, for JUnit, its results file; any other end is procio's to say (`outcome_verdict`), but a hang, the limit
/// or an outside signal is `broken` when `log` says the run broke or cannot be read (`broken_line`). With `rerun`, a
/// run that exits and fails only because named tests failed has those tests run once more, alone, through `start`
/// (`rerun_failed`): its output is appended to `log`, and a rerun where every one of them passes makes the outcome
/// `flaky` with those entries flaky. The missing tests are found after that; a run that narrowed, and a `command`
/// check's run whose tests went uncounted, report none. The covered code is then read again where the run happened,
/// after any rerun, over exactly those package paths (`hash_after`): a changed hash is `broken` (`stood_still`).
#[allow(clippy::too_many_arguments)] // each caller passes its own `start`, `package` and `rerun`
pub(crate) fn run_check_with(
    check: &Check,
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
    package: Option<&[String]>,
    rerun: bool,
    start: &dyn Fn(&RunSpec) -> RunReport,
) -> CheckRun {
    let (before, package) = match before_and_package(check, repo_root, options.before.as_ref(), package) {
        Ok(read) => read,
        Err(error) => return not_started(broken(format!("could not read the covered code: {error}"), None), None),
    };
    let code_before = Some(before.hash.clone());
    let reader = match reader_for(check) {
        Ok(reader) => reader,
        Err(tool) => return not_started(not_available(tool), code_before),
    };
    let copy = match options.sealed.then(|| write_sealed_copy(&before.entries, repo_root, scratch)).transpose() {
        Ok(copy) => copy,
        Err(reason) => return not_started(broken(reason, None), code_before),
    };
    let root = copy.as_ref().map_or(repo_root, |copy| copy.root.as_path());
    let cmd = run_command(check, root, &options.names);
    let program = cmd.program.to_string_lossy().into_owned();
    let cwd = cmd.cwd.clone().unwrap_or_else(|| root.to_path_buf());
    let roots = repo_roots(root);
    let roots = roots.each_ref().map(PathBuf::as_path);
    // The program is looked for the way the run will start it (its cwd, its PATH); the other tools on this PATH.
    let found = |tool: &str| (if tool == program { procio::which_for(&cmd) } else { procio::which(tool) }).is_some();
    if let Some(tool) = missing_tool(&check.tools, reader, &program, found) {
        return not_started(unfound_tool(tool, &roots, &cwd, Path::exists), code_before);
    }
    let (results, moved_results) =
        match results_path(check, reader, root, scratch, (!options.sealed).then_some(repo_root)) {
            Ok(paths) => paths,
            Err(reason) => return not_started(broken(reason, None), code_before),
        };
    let spec = RunSpec {
        limit: check.limit_secs.map(Duration::from_secs),
        hang_window: Duration::from_secs(check.idle_secs),
        kill_grace: watch.kill_grace,
        tick: watch.tick,
        alive_every: watch.alive_every,
        pass_through: watch.pass_through,
        ..RunSpec::new(cmd, log.to_path_buf())
    };
    let report = start(&spec);
    let present = || cwd.join(&program).exists();
    let line = || broken_line(reader, &check.broken_when, &RunLog::file(log));
    let (outcome, entries, results_file) = match &report.outcome {
        ProcOutcome::Exited { code } => {
            let (outcome, entries, results_file) =
                read_exited(check, reader, root, &cwd, &program, *code, log, results);
            let first = (outcome, entries);
            let (outcome, entries) =
                if rerun { rerun_failed(check, reader, root, log, scratch, &spec, start, first) } else { first };
            (outcome, entries, results_file)
        }
        end => (outcome_verdict(end, &program, inside_repo(&program, &cwd, &roots), &present, &line), vec![], None),
    };
    let tests_not_counted = reader == Reader::Command && entries.is_empty();
    let read = !tests_not_counted
        && matches!(outcome.verdict, Verdict::Proven | Verdict::Flaky | Verdict::Failed | Verdict::NoTests);
    let missing = missing_for(options.last_tests.as_deref(), narrows(check, &options.names), read, &entries);
    let (outcome, code_after) = match hash_after(root, check, &package) {
        Ok(after) => (stood_still(outcome, &before.hash, &after), Some(after)),
        Err(error) => {
            (broken(format!("could not read the covered code after the run: {error}"), outcome.exit_code), None)
        }
    };
    let results_file = match copy {
        Some(_) => results_file.and_then(|path| move_results_aside(&path, scratch, "results-from-sealed-").ok()?),
        None => results_file,
    };
    CheckRun { outcome, entries, tests_not_counted, report: Some(report), code_before, code_after, missing,
        results_file, moved_results }
}
