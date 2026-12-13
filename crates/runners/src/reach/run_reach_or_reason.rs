use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::reach_command_or_reason::reach_command_or_reason;
use crate::run::{run_check_and_versions_with, CheckRun, RunOptions, Watch};

const ZERO_TESTS: &str = "the narrowed run ran no test";

type ReachRun = (CheckRun, BTreeMap<String, String>, Option<String>);

pub fn run_reach_or_reason(
    check: &Check,
    files: &[String],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> Result<ReachRun, String> {
    let run = reach_command_or_reason(check, files, repo_root)?;
    let options = RunOptions { names: Vec::new(), last_tests: None, ..options.clone() };
    let execute = |check: &Check| run_check_and_versions_with(check, repo_root, log, scratch, watch, &options, false);
    let (result, versions) = execute(&Check { run, ..check.clone() });
    if result.outcome.verdict != receipts::Verdict::NoTests {
        return Ok((result, versions, None));
    }
    let (whole, versions) = execute(check);
    Ok((whole, versions, Some(ZERO_TESTS.to_string())))
}
