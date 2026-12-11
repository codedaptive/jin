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
use super::unfound_tool::unfound_tool;
use super::{after_read::after_read, inside_repo::inside_repo, repo_roots::repo_roots, CheckRun, RunOptions, Watch};
use super::{run_token_folder, RunToken, TokenAt, RUN_TOKEN_VAR};
use crate::{sealed::write_sealed_copy, text::RunLog};

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_check_with(
    check: &Check,
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
    package: Option<&[String]>,
    rerun: bool,
    token: TokenAt<'_>,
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
    let mut cmd = run_command(check, root, &options.names);
    let program = cmd.program.to_string_lossy().into_owned();
    let cwd = cmd.cwd.clone().unwrap_or_else(|| root.to_path_buf());
    let roots = repo_roots(root);
    let roots = roots.each_ref().map(PathBuf::as_path);
    let found = |tool: &str| (if tool == program { procio::which_for(&cmd) } else { procio::which(tool) }).is_some();
    if let Some(tool) = missing_tool(&check.tools, reader, &program, found) {
        return not_started(unfound_tool(tool, &roots, &cwd, Path::exists), code_before);
    }
    let (results, moved_results) =
        match results_path(check, reader, root, scratch, (!options.sealed).then_some(repo_root)) {
            Ok(paths) => paths,
            Err(reason) => return not_started(broken(reason, None), code_before),
        };
    let made: Result<RunToken, String>;
    let token = match token {
        TokenAt::Given(given) => Ok(given),
        TokenAt::Store => {
            made = RunToken::make(&run_token_folder(repo_root));
            made.as_ref()
        }
        TokenAt::In(folder) => {
            made = RunToken::make(folder);
            made.as_ref()
        }
    };
    let token = match token {
        Ok(token) => token,
        Err(reason) => return not_started(broken(reason.clone(), None), code_before),
    };
    cmd.env.push((RUN_TOKEN_VAR.into(), token.path().as_os_str().to_owned()));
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
    let (outcome, code_after) = after_read(root, check, &before, &package, outcome);
    let results_file = match copy {
        Some(_) => results_file.and_then(|path| move_results_aside(&path, scratch, "results-from-sealed-").ok()?),
        None => results_file,
    };
    CheckRun { outcome, entries, tests_not_counted, report: Some(report), code_before, code_after, missing,
        results_file, moved_results }
}
