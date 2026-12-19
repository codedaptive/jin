use crate::{Package, Swift, shown};
use cjin_cases::RunnerConfig;
use std::{collections::BTreeMap, sync::atomic::Ordering};

impl Swift<'_> {
    pub(crate) fn build(&self, runner: &RunnerConfig, package: &Package) -> Result<BTreeMap<String, String>, String> {
        if let Some(done) = self.built.lock().unwrap_or_else(|e| e.into_inner()).get(&package.root) {
            return done.clone();
        }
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
        let args = ["build", "--build-tests", "--scratch-path", &scratch, "--jobs", &jobs];
        let mut command = std::process::Command::new(&swift);
        command.args(args).current_dir(&cwd);
        let done = cjin_runner::run_bounded(&mut command)
            .and_then(|ended| ended.build_output(&format!("{swift} {}", args.join(" "))))
            .map(|_| before)
            .map_err(|e| match e.strip_prefix("1:") {
                Some(failed) => format!("1:the Swift build of the tests of {} failed: {failed}", shown(&package.root)),
                None if e.starts_with("4:") || cjin_runner::at_bound(&e) => e,
                None => format!("4:the Swift build of the tests of {} failed: {e}", shown(&package.root)),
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
        self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(package.root.clone(), done.clone());
        done
    }
}
