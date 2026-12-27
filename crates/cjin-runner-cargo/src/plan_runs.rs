use super::libtest_run::LibtestRun;
use super::libtest_runs::libtest_runs;
use super::measured::measured;
use super::{Cargo, TestCase};
use std::ffi::{OsStr, OsString};

const THREADS: &str = "--test-threads=1";
const PATH_MAX: usize = if cfg!(target_os = "macos") { 1024 } else { 4096 };
const UNSEEN_BYTES: usize = {
    let names = cjin_tracer::ACCEPTED_UNSEEN;
    let mut bytes = names.len().saturating_sub(1);
    let mut i = 0;
    while i < names.len() {
        bytes += names[i].len();
        i += 1;
    }
    bytes
};
const CHILD_ENV_HEADROOM: [usize; 15] = [
    "JIN_SYSTEM_TOOLS=cc:c++:clang:clang++:ld:ld64:xcrun:ar:*".len(),
    "PATH=".len() + PATH_MAX + ":".len(),
    "JIN_TOOLS=".len() + PATH_MAX,
    "JIN_UNSEEN=".len() + UNSEEN_BYTES,
    "TMPDIR=".len() + PATH_MAX,
    "LANG=C.UTF-8".len(),
    "LC_ALL=C.UTF-8".len(),
    "TZ=UTC".len(),
    "HOME=".len() + PATH_MAX,
    "XDG_CONFIG_HOME=".len() + PATH_MAX + "/.config".len(),
    "XDG_DATA_HOME=".len() + PATH_MAX + "/.local/share".len(),
    "XDG_CACHE_HOME=".len() + PATH_MAX + "/.cache".len(),
    "XDG_STATE_HOME=".len() + PATH_MAX + "/.local/state".len(),
    "DYLD_INSERT_LIBRARIES=".len() + PATH_MAX + ":".len(),
    "JIN_TRACE_DIR=".len() + PATH_MAX,
];

impl Cargo<'_> {
    pub(super) fn plan_runs(
        &self, case: &TestCase, names: &[&str], listed: Option<&[(String, bool)]>, program: &OsStr, env: &[(String, String)],
    ) -> Result<Vec<LibtestRun>, cjin_runner::StepFault> {
        let fixed = fixed_size(program, env, &std::env::vars_os().collect::<Vec<_>>(), cfg!(unix));
        let file = match self.test_file(case) {
            Ok(file) => file,
            Err(cjin_runner::StepFault::Run(cjin_runner::RunFault::Failed(_))) => case.file(),
            Err(stop) => return Err(stop),
        };
        let (mut runs, line) = libtest_runs(&file, names, listed, fixed, cjin_runner::arg_max());
        if let Some(line) = line {
            let mut notes = self.notes.lock().unwrap_or_else(|e| e.into_inner());
            record_split(&mut notes, &file, line);
        }
        for run in &mut runs { run.args.push(THREADS.into()); }
        Ok(runs)
    }
}

fn record_split(notes: &mut std::collections::BTreeSet<String>, file: &str, line: String) {
    if !notes.iter().any(|note| note.rsplit_once(": ").is_some_and(|(path, _)| path == file)) {
        notes.insert(line);
    }
}

fn fixed_size(
    program: &OsStr, env: &[(String, String)], inherited: &[(OsString, OsString)], counts_env: bool,
) -> usize {
    let command = measured(program.len()) + measured(THREADS.len());
    if !counts_env { return command; }
    command
        + CHILD_ENV_HEADROOM.into_iter().map(measured).sum::<usize>()
        + env.iter().map(|(key, value)| measured(key.len() + 1 + value.len())).sum::<usize>()
        + inherited.iter().map(|(key, value)| measured(key.len() + 1 + value.len())).sum::<usize>()
}

#[cfg(test)]
#[path = "plan_runs_tests.rs"]
mod tests;
