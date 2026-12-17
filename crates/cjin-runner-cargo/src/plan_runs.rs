use super::libtest_run::LibtestRun;
use super::libtest_runs::libtest_runs;
use super::measured::measured;
use super::{Cargo, TestCase};
use std::ffi::OsString;

const THREADS: &str = "--test-threads=1";

impl Cargo<'_> {
    pub(super) fn plan_runs(
        &self, case: &TestCase, names: &[&str], listed: Option<&[String]>, program: &str, env: &[(String, String)],
    ) -> Vec<LibtestRun> {
        let fixed = fixed_size(program, env, &std::env::vars_os().collect::<Vec<_>>(), cfg!(unix));
        let file = self.test_file(case).unwrap_or_else(|_| case.file());
        let (mut runs, line) = libtest_runs(&file, names, listed, fixed, cjin_runner::arg_max());
        if let Some(line) = line {
            let mut notes = self.notes.lock().unwrap_or_else(|e| e.into_inner());
            if !notes.contains(&line) { notes.push(line); }
        }
        for run in &mut runs { run.args.push(THREADS.into()); }
        runs
    }
}

fn fixed_size(
    program: &str, env: &[(String, String)], inherited: &[(OsString, OsString)], counts_env: bool,
) -> usize {
    let command = measured(program.len()) + measured(THREADS.len());
    if !counts_env { return command; }
    command
        + env.iter().map(|(key, value)| measured(key.len() + 1 + value.len())).sum::<usize>()
        + inherited.iter().map(|(key, value)| measured(key.len() + 1 + value.len())).sum::<usize>()
}

#[cfg(test)]
#[path = "plan_runs_tests.rs"]
mod tests;
