use super::{build_level_rows, Cargo, RunError, TestCase, TestKind, TestRun};
use cjin_cases::RunnerConfig;
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunFault, Runner, UncollectedBuild};

impl Runner for Cargo<'_> {
    fn tool_versions(&self, _runner: &RunnerConfig, root: &std::path::Path) -> Option<Vec<(String, String)>> {
        self.learned_versions(root)
    }

    fn root_of(&self, _runner: &RunnerConfig, case: &TestCase) -> Option<String> {
        self.version_root(case)
    }

    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> { self.ting_failed.get().cloned() }

    fn file_of(&self, case: &TestCase) -> Result<String, RunFault> {
        self.test_file(case).map_err(|error| match error {
            cjin_runner::StepFault::Run(run) => run,
            cjin_runner::StepFault::Tool(met) => RunFault::Failed(met.fault.error(&met.cause)),
        })
    }

    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.stored_file(case)
    }

    fn kept_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.kept_file(case)
    }

    fn is_test_module(&self, file: &str) -> bool {
        Cargo::is_test_module(self, file)
    }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let mut discovery = self.collected_listing(runner, root)?;
        cjin_runner::mark_unreadable(self.ctx.evaluator.top(), &mut discovery.uncollected);
        Ok(discovery)
    }

    fn take_listing_build_records(&self, root: &str) -> cjin_runner::BuildRecords {
        self.store.listings.lock().unwrap_or_else(|e| e.into_inner()).remove(root).unwrap_or_default()
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let case = cases.first().ok_or_else(|| "empty cargo selection".to_string())?;
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else {
            return Err(format!("{} is not a cargo test", case.id).into());
        };
        let names = cases.iter().map(|c| match &c.kind {
            TestKind::Cargo { root: r, kind: k, target: t, name }
                if c.runner == case.runner && r == root && k == kind && t == target => Ok(name.as_str()),
            _ => Err(format!("{} is outside the selected cargo target", c.id)),
        }).collect::<Result<Vec<_>, _>>()?;
        if kind == "doc" && names.len() != 1 { return Err("rustdoc requires an isolated example".to_string().into()); }
        let runs = self.trace(cases, &names).map_err(|e| self.bound_faults.attach_run(root, e))?;
        self.store.ended(runs)
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return None };
        self.built_from_target(root, kind, target, file)
    }

    fn uncollected_builds_from(&self, root: &str, source: &str, file: &str) -> UncollectedBuild {
        self.uncollected_built_from(root, source, file)
    }

    fn chain(&self, case: &TestCase) -> Chain {
        let TestKind::Cargo { root, .. } = &case.kind else { return Chain::CannotTell };
        Chain::Rows(build_level_rows(&self.ctx, root))
    }

    fn faults_left(&self) -> Vec<MetFault> {
        self.build_started.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.build_changes.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.failed_reads.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.untracked_failed.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.failed_lists.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.unread_builds.lock().unwrap_or_else(|e| e.into_inner()).clear();
        for batch in self.listing_builds.lock().unwrap_or_else(|e| e.into_inner()).drain(..).filter(|batch| !batch.kept) {
            self.store.drop_build_reads(batch.reads);
        }
        if let Some(met) = self.store.unnamed_failure() {
            self.bound_faults.record("\0store", met);
        }
        cjin_runner::BoundFaults::drain_together(&[&self.bound_faults])
    }
}

#[cfg(test)]
#[path = "runner_for_cargo_tests.rs"]
mod tests;
