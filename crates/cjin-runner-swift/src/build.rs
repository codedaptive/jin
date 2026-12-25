use crate::{Package, Swift, shown};
use cjin_cases::RunnerConfig;
use std::{collections::{BTreeMap, BTreeSet}, sync::atomic::Ordering};

pub(super) type Untracked = BTreeMap<String, BTreeSet<String>>;
pub(super) type Build = (BTreeMap<String, String>, Untracked);

impl Swift<'_> {
    pub(crate) fn build(&self, runner: &RunnerConfig, package: &Package, reason: &str) -> Result<Build, String> {
        if self.planning {
            return Err(format!("{}: its tests need a build, and a call that writes nothing builds nothing. Next: cjin prove.", shown(&package.root)));
        }
        if let Some(done) = self.built.lock().unwrap_or_else(|e| e.into_inner()).get(&package.root) {
            return done.clone();
        }
        self.builds.unpend(&package.root);
        let swift = self.swift(Some(runner));
        let (now, untracked) = self.record_of(&swift, package)?;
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
        let command = cjin_runner::cmd(&swift, &["build", "--build-tests", "--scratch-path", &scratch, "--cache-path", &self.package_cache(), "--jobs", &jobs], &cwd, &[]);
        let done = cjin_runner::run_build(&command, reason)
            .map(|_| (before, untracked))
            .map_err(|e| match e.strip_prefix("1:") {
                Some(failed) => format!("1:the Swift build of the tests of {} failed: {failed}", shown(&package.root)),
                None => e,
            });
        if done.as_ref().is_ok_and(|(_, extra)| extra.is_empty())
            && self.record_of(&swift, package).is_ok_and(|(after, extra)| extra.is_empty() && after == now) {
            self.builds.pend(&package.root, &now);
        }
        let tests = package.targets.iter().filter(|t| t.test).count();
        if done.is_ok() && tests > 1 {
            self.note(&format!(
                "swift: SwiftPM has no documented option that builds fewer than all the test targets of a package, so the \
                 build of {} built all {tests} of them (ruling 60): a cost of the run, whatever was selected.", shown(&package.root)
            ));
        }
        self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(package.root.clone(), done.clone());
        done
    }
}
