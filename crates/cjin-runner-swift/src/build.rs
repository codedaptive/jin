use crate::{Package, Swift, shown};
use cjin_cases::RunnerConfig;
use cjin_runner::{run_bounded, version_question};
use std::{collections::BTreeMap, process::Command, sync::atomic::Ordering};

impl Swift<'_> {
    fn build_version(&self, key: &(String, String), swift: &str, cwd: &std::path::Path) -> Result<String, String> {
        if let Some(answer) = self.versions.lock().unwrap_or_else(|e| e.into_inner()).get(key) {
            return answer.clone();
        }
        let answer = version_question(
            run_bounded(Command::new(swift).arg("--version").current_dir(cwd)),
            "swift", "swift --version", &key.1,
        );
        self.versions.lock().unwrap_or_else(|e| e.into_inner()).entry(key.clone()).or_insert(answer).clone()
    }

    pub(crate) fn build(&self, runner: &RunnerConfig, package: &Package, reason: &str) -> Result<BTreeMap<String, String>, String> {
        let key = (runner.name.clone(), package.root.clone());
        if let Some(done) = self.built.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return done.clone();
        }
        let swift = self.swift(Some(runner));
        let cwd = self.ctx.evaluator.top().join(&package.root);
        if !self.planning {
            if let Err(fault) = self.build_version(&key, &swift, &cwd) {
                self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(key, Err(fault.clone()));
                return Err(fault);
            }
        }
        let now = self.record_of(&swift, package)?;
        let mut before = BTreeMap::new();
        for target in package.targets.iter().filter(|t| t.test) {
            for (key, hash) in &now.targets[&target.name].files {
                if let Some((_, name)) = key.split_once(':') {
                    before.insert(name.to_owned(), hash.clone());
                }
            }
        }
        let scratch = self.scratch(&package.root)?.to_string_lossy().into_owned();
        self.builds.prune(&package.root, &now).map_err(|e| format!("4:{scratch}: {e}"))?;
        let jobs = self.jobs.load(Ordering::Relaxed).max(1).to_string();
        let mut command = std::process::Command::new(&swift);
        command.args(["build", "--build-tests", "--scratch-path", &scratch, "--jobs", &jobs]).current_dir(&cwd);
        let done = cjin_runner::run_build(&mut command, reason)
            .map(|_| before)
            .map_err(|e| match e.strip_prefix("1:") {
                Some(failed) => format!("1:the Swift build of the tests of {} failed: {failed}", shown(&package.root)),
                None => e,
            });
        if done.is_ok() && self.record_of(&swift, package).as_ref() == Ok(&now) {
            self.builds.place(&package.root, &now);
        }
        let tests = package.targets.iter().filter(|t| t.test).count();
        if done.is_ok() && tests > 1 {
            self.note(&format!(
                "swift: SwiftPM has no documented option that builds fewer than all the test targets of a package, so the \
                 build of {} built all {tests} of them (ruling 60): a cost of the run, whatever was selected.", shown(&package.root)
            ));
        }
        self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(key, done.clone());
        done
    }
}
