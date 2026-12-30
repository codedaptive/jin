use crate::{Package, Swift, prune_fault::prune_fault, shown};
use cjin_cases::RunnerConfig;
use cjin_runner::{RunFault, StepFault};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Untracked = BTreeMap<String, BTreeSet<String>>;
type Build = (BTreeMap<String, String>, Untracked);
pub(super) type CachedBuild = Result<Build, StepFault>;

impl Swift<'_> {
    pub(crate) fn build(&self, runner: &RunnerConfig, package: &Package, reason: &str) -> CachedBuild {
        if self.planning {
            return Err(format!("{}: its tests need a build, and a call that writes nothing builds nothing. Next: cjin prove.", shown(&package.root)).into());
        }
        if let Some(done) = self.built.lock().unwrap_or_else(|e| e.into_inner()).get(&package.root) {
            return done.clone();
        }
        self.builds.unpend(&package.root);
        let swift = self.swift(Some(runner));
        self.build_version(runner, &swift, &package.root, reason)?;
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
        self.builds.prune(&package.root, &now).map_err(|e| prune_fault(&scratch, &e))?;
        let cwd = self.ctx.evaluator.top().join(&package.root);
        let command = cjin_runner::cmd(&swift, &["build", "--build-tests", "--scratch-path", &scratch, "--cache-path", &self.package_cache()], &cwd, &[]);
        let result = cjin_runner::run_build(&command, "build-timeout", &self.bound_faults, &package.root);
        let done: CachedBuild = result.map(|_| (before, untracked)).map_err(|fault| {
            let StepFault::Run(RunFault::Failed(message)) = &fault else { return fault };
            let Some((code, failed)) = message.split_once(':') else { return fault };
            format!("{code}:the Swift build of the tests of {} failed: {failed}", shown(&package.root)).into()
        });
        if done.as_ref().is_ok_and(|(_, extra)| extra.is_empty()) {
            match self.record_of(&swift, package) {
                Ok((after, extra)) if extra.is_empty() && after == now => self.builds.pend(&package.root, &now),
                Err(stop @ StepFault::Run(RunFault::Stopped(..))) => return Err(stop),
                _ => {}
            }
        }
        let tests = package.targets.iter().filter(|t| t.test).count();
        if done.is_ok() && tests > 1 {
            self.note(&format!(
                "swift: SwiftPM has no documented option that builds fewer than all the test targets of a package, so the \
                 build of {} built all {tests} of them: a cost of the run, whatever was selected.", shown(&package.root)
            ));
        }
        self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(package.root.clone(), done.clone());
        done
    }
}
