use crate::builds_product::builds_product;
use crate::cases::{FileKind, Listed};
use crate::listed_in::listed_in;
use crate::prove::Run;
use crate::unplaced_left_out::unplaced_left_out;
use crate::{listed_as, undeclared_test_file, Declared};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn classify_listed(
        &mut self, tests: Vec<TestCase>, configs: &[RunnerConfig], feedback_configs: &[RunnerConfig],
        without_level: &BTreeMap<String, Declared>, report: &mut Report,
    ) -> Result<(), cjin_runner::RunFault> {
        let world = self.world;
        let mut undeclared: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut held = BTreeSet::new();
        let mut unplaced: BTreeSet<String> = BTreeSet::new();
        let mut unplaced_left: BTreeSet<String> = BTreeSet::new();
        let mut tests = tests.into_iter();
        while let Some(case) = tests.next() {
            let Some(config) = world.config.runner(&case.runner) else { continue };
            let (file, kind, holder) = match self.classify_case(&case, world.runners.runner(&config.kind), &mut held) {
                Ok(placed) => placed,
                Err(error) => {
                    self.listing_cut.unclassified = std::iter::once(case).chain(tests).collect();
                    return Err(error);
                }
            };
            if file.ends_with('/') {
                unplaced.insert(case.id.clone());
            } else if kind == FileKind::Undeclared {
                undeclared.entry(file.clone()).or_default().insert(case.id.clone());
            }
            if unplaced_left_out(&self.scope.tree, self.ask.zone.is_some(), kind, &file)
                || holder.as_ref().is_some_and(|h| held.contains(h) && without_level.contains_key(h)) {
                unplaced_left.insert(case.id.clone());
            }
            let Some(source) = listed_source(&case, configs, feedback_configs, &self.listed) else { continue };
            self.listed.entry(source).or_default().push(Listed { case, file, kind, holder });
        }
        self.redeclare(&mut undeclared);
        if !unplaced.is_empty() {
            report.findings.push(format!(
                "Ting could not place {} listed tests in a file: {}; each belongs to its test target as a whole, runs at the \
                 lowest level a declared test file of that target holds (when none does, where an undeclared test file runs: \
                 in a zone, of that zone at the lowest level and of the repository node at the lowest level above the zones; \
                 in no zone, of the repository node at the lowest level above the zones; when `levels` has no level above \
                 the zones, a test in no zone is named and left out), and runs when any file the target is built from \
                 changes. The cause is Ting's index, not the repository.",
                unplaced.len(), unplaced.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        self.note_undeclared(undeclared, held, &unplaced_left, without_level, report);
        Ok(())
    }

    fn classify_case(
        &mut self, case: &TestCase, runner: &dyn cjin_runner::Runner, held: &mut BTreeSet<String>,
    ) -> Result<(String, FileKind, Option<String>), cjin_runner::RunFault> {
        let file = runner.file_of(case)?;
        if file.ends_with('/') {
            let holder = self.scope.held_by(self.world, runner.holder_of(case), |h| listed_as(case, h, runner), held)?;
            let kind = match holder.is_some() || self.scope.target_level(&file).is_some() {
                true => FileKind::Target,
                false if builds_product(case) => FileKind::Product,
                false => FileKind::Untold,
            };
            return Ok((file, kind, holder));
        }
        let kind = if undeclared_test_file(&file, &self.scope.declared, listed_as(case, &file, runner)) {
            FileKind::Undeclared
        } else if self.scope.declared.contains_key(&file) {
            FileKind::Declared
        } else {
            FileKind::Product
        };
        Ok((file, kind, None))
    }
}

fn listed_source(
    case: &TestCase, configs: &[RunnerConfig], feedback_configs: &[RunnerConfig], listed: &BTreeMap<String, Vec<Listed>>,
) -> Option<String> {
    let targets = configs.iter().chain(feedback_configs).filter(|config| config.name == case.runner)
        .flat_map(|config| config.roots.iter().map(|root| root.path.as_str()))
        .filter(|target| listed.contains_key(&format!("{}:{target}", case.runner)));
    listed_in(case, targets).map(|target| format!("{}:{target}", case.runner))
}

#[cfg(test)]
#[path = "classify_listed_tests.rs"]
mod tests;
