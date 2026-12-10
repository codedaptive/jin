//! `rerun_failed`: a failed run's failing tests run once more, alone, and folded into its outcome (spec s11, a flaky
//! test is rerun once, and recorded).
//!
//! No sibling unit tests: it starts a real program and writes, reads and removes real files, which a unit test may not.
//! Its decisions are `rerun_names`' and `merge_rerun`'s, each with its own tests. `tests/run_check/flaky.rs` drives a
//! rerun that passes, one that fails again, one that exits 126, one killed by another, one killed after it printed a
//! full-disk line, one that passes its limit and one whose program is gone; no test drives `read_rerun`'s arms for a
//! rerun that hung or could not start.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use checks::Check;
use procio::{Outcome as ProcOutcome, RunReport, RunSpec};
use receipts::{Outcome, Verdict};

use super::broken_line::broken_line;
use super::inside_repo::inside_repo;
use super::merge_rerun::merge_rerun;
use super::outcome_verdict::outcome_verdict;
use super::read_exited::read_exited;
use super::reader::Reader;
use super::repo_roots::repo_roots;
use super::rerun_names::rerun_names;
use super::run_command::run_command;
use crate::text::RunLog;
use crate::TestEntry;

/// Tells apart the rerun logs of runs at once in one process; the process id tells apart processes.
static NEXT_LOG: AtomicU64 = AtomicU64::new(0);

/// The `first` run's outcome and entries, with its failing tests rerun once when `rerun_names` names them: the narrowed
/// command (`run_command` for those names, from `root`) started by `start` with the first run's `spec` (its limit,
/// watch, environment and folder) but a log of its own in `scratch`, since a logged run truncates its log. That log's
/// bytes are appended to `log`, below what the first run logged, and the file is removed. A rerun that exits is read by
/// `reader` from its log (never with a results file: a JUnit check is never rerun); `merge_rerun` gives the result. A
/// rerun that does not exit is read only for a line that says it broke, or why its log could not be read
/// (`broken_line`): one that hung, passed its limit or was killed by another is `broken` with that reason when there is
/// one, else `hung`, and one that could not start or whose program is not installed takes procio's outcome
/// (`outcome_verdict`), each with no entries, so `merge_rerun` keeps the first run and adds a clause to its reason. A
/// rerun whose log cannot be made, read or appended to `log` gives no rerun result, so the first run stands. Nothing is
/// rerun, and `first` comes back as it is, when `rerun_names` gives None.
#[allow(clippy::too_many_arguments)] // the first run's own parts, as `run_check_with` holds them
pub(crate) fn rerun_failed(
    check: &Check,
    reader: Reader,
    root: &Path,
    log: &Path,
    scratch: &Path,
    spec: &RunSpec,
    start: &dyn Fn(&RunSpec) -> RunReport,
    first: (Outcome, Vec<TestEntry>),
) -> (Outcome, Vec<TestEntry>) {
    let (outcome, entries) = first;
    let Some(names) = rerun_names(check, &outcome, &entries) else { return (outcome, entries) };
    let rerun_log =
        scratch.join(format!("rerun-failed-{}-{}.log", process::id(), NEXT_LOG.fetch_add(1, Ordering::Relaxed)));
    let rerun = fs::create_dir_all(scratch).ok().and_then(|()| {
        let cmd = run_command(check, root, &names);
        let program = cmd.program.to_string_lossy().into_owned();
        let report = start(&RunSpec { cmd, log: rerun_log.clone(), ..spec.clone() });
        read_rerun(check, reader, root, spec.cmd.cwd.as_deref().unwrap_or(root), &program, &report, &rerun_log, log)
    });
    // Its bytes are in `log` by now, or the rerun counts for nothing; a file that cannot be removed goes with scratch.
    let _ = fs::remove_file(&rerun_log);
    merge_rerun(outcome, entries, &names, rerun)
}

/// The rerun's outcome and entries after its log is appended to `log`, read with `cwd` as the folder it started in and
/// `program` as the program it started; one that did not exit has no entries and, when it did not finish (hung, over
/// its limit, killed by another), is `broken` with the line from `rerun_log` that says it broke, or why `rerun_log`
/// could not be read (`broken_line`), or `hung` when it gave neither; else it takes procio's outcome. None when its log
/// could not be read or appended.
#[allow(clippy::too_many_arguments)] // the rerun's own parts, as `rerun_failed` holds them
fn read_rerun(
    check: &Check,
    reader: Reader,
    root: &Path,
    cwd: &Path,
    program: &str,
    report: &RunReport,
    rerun_log: &Path,
    log: &Path,
) -> Option<(Outcome, Vec<TestEntry>)> {
    let mut rerun = File::open(rerun_log).ok()?;
    OpenOptions::new().append(true).open(log).and_then(|mut file| io::copy(&mut rerun, &mut file)).ok()?;
    let roots = repo_roots(root);
    let roots = roots.each_ref().map(PathBuf::as_path);
    let inside = inside_repo(program, cwd, &roots);
    let present = || cwd.join(program).exists();
    match report.outcome {
        ProcOutcome::Exited { code } => {
            let (outcome, entries, _) = read_exited(check, reader, root, cwd, program, code, rerun_log, None);
            Some((outcome, entries))
        }
        ProcOutcome::Hung | ProcOutcome::OverLimit | ProcOutcome::KilledByOther { .. } => {
            let line = broken_line(reader, &check.broken_when, &RunLog::file(rerun_log));
            let outcome = outcome_verdict(&report.outcome, program, inside, &present, &|| line.clone());
            let verdict = if line.is_some() { outcome.verdict } else { Verdict::Hung };
            Some((Outcome { verdict, ..outcome }, Vec::new()))
        }
        ProcOutcome::NotInstalled | ProcOutcome::CouldNotStart { .. } => {
            Some((outcome_verdict(&report.outcome, program, inside, &present, &|| None), Vec::new()))
        }
    }
}
