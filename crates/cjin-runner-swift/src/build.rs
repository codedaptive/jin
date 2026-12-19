use crate::{Package, Swift, command, shown};
use cjin_cases::RunnerConfig;
use std::{collections::BTreeMap, sync::atomic::Ordering, time::SystemTime};

impl Swift<'_> {
    pub(crate) fn build(&self, runner: &RunnerConfig, package: &Package, reason: &str) -> Result<BTreeMap<String, String>, String> {
        if let Some((_, done)) = self.built.lock().unwrap_or_else(|e| e.into_inner()).get(&package.root) {
            return done.clone();
        }
        let started = SystemTime::now();
        let swift = self.swift(Some(runner));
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
        let cwd = self.ctx.evaluator.top().join(&package.root);
        let done = command::run(&swift, &["build", "--build-tests", "--scratch-path", &scratch, "--jobs", &jobs], &cwd, reason)
            .map(|_| before).map_err(|e| {
                if e.starts_with("4:") || cjin_runner::at_bound(&e) || cjin_runner::ended_by_stop(&e) {
                    return e;
                }
                format!("the Swift build of the tests of {} failed: {e}", shown(&package.root))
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
        self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(package.root.clone(), (started, done.clone()));
        done
    }
}
