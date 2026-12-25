use crate::builds_product::builds_product;
use crate::cases::{id_path, FileKind, Listed};
use crate::prove::Run;
use crate::scope::within;
use crate::unplaced_left_out::unplaced_left_out;
use crate::{listed_as, undeclared_test_file, Declared};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn classify_listed(
        &mut self, tests: Vec<TestCase>, configs: &[RunnerConfig], feedback_configs: &[RunnerConfig],
        without_level: &BTreeMap<String, Declared>, report: &mut Report,
    ) -> Result<(), String> {
        let runners = self.world.runners;
        let mut undeclared: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut unplaced: BTreeSet<String> = BTreeSet::new();
        let mut unplaced_left: BTreeSet<String> = BTreeSet::new();
        for case in tests {
            let Some(config) = self.world.config.runner(&case.runner).cloned() else { continue };
            let file = runners.runner(&config.kind).file_of(&case)?;
            let mut holder = None;
            let kind = if file.ends_with('/') {
                unplaced.insert(case.id.clone());
                holder = runners.runner(&config.kind).holder_of(&case).filter(|h| self.scope.declared.contains_key(h));
                match holder.is_some() || self.scope.target_level(&file).is_some() {
                    true => FileKind::Target,
                    false if builds_product(&case) => FileKind::Product,
                    false => FileKind::Untold,
                }
            } else if undeclared_test_file(
                &file,
                &self.scope.declared,
                listed_as(&case, &file, runners.runner(&config.kind)),
            ) {
                undeclared.entry(file.clone()).or_default().insert(case.id.clone());
                FileKind::Undeclared
            } else if self.scope.declared.contains_key(&file) {
                FileKind::Declared
            } else {
                FileKind::Product
            };
            if unplaced_left_out(&self.scope.tree, self.ask.zone.is_some(), kind, &file) {
                unplaced_left.insert(case.id.clone());
            }
            let path = id_path(&case);
            let listed_in = configs.iter().chain(feedback_configs).filter(|c| c.name == config.name).flat_map(|c| c.roots.iter().map(|r| &r.path))
                .filter(|target| within(std::slice::from_ref(*target), &path) || path.ends_with('/') && within(&[path.trim_end_matches('/').to_string()], target))
                .max_by_key(|target| target.len()).cloned();
            let Some(target) = listed_in else { continue };
            self.listed.entry(format!("{}:{target}", config.name)).or_default().push(Listed { case, file, kind, holder });
        }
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
        self.note_undeclared(undeclared, &unplaced_left, without_level, report);
        Ok(())
    }
}
