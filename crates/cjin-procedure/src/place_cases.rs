use crate::prove::Run;
use crate::cases::{id_path, FileKind, Listed};
use crate::scope::within;
use crate::untold_test::untold_test;
use crate::{listed_as, undeclared_test_file};
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_nodes::undeclared_levels;
use cjin_report::Report;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn place_cases(&mut self, configs: &[RunnerConfig], tests: Vec<TestCase>, report: &mut Report) -> Result<(), String> {
        let world = self.world;
        let runners = world.runners;
        let mut undeclared: BTreeSet<String> = BTreeSet::new();
        let mut unplaced: BTreeSet<String> = BTreeSet::new();
        let mut untold = Vec::new();
        for case in tests {
            let Some(config) = world.config.runner(&case.runner).cloned() else { continue };
            let file = runners.runner(&config.kind).file_of(&case).map_err(crate::file_of_fault::file_of_fault)?;
            let unit = matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin");
            let mut holder = None;
            let kind = if file.ends_with('/') {
                unplaced.insert(case.id.clone());
                holder = runners.runner(&config.kind).holder_of(&case).filter(|h| self.scope.declared.contains_key(h));
                match self.scope.target_level(&file) {
                    _ if holder.is_some() => FileKind::Target,
                    Ok(_) => FileKind::Target,
                    Err(levels) if levels.is_empty() && unit => FileKind::Product,
                    Err(levels) => {
                        if self.scope.admits(&file, None) {
                            untold.push(untold_test(&case.id, &file, &levels));
                        }
                        FileKind::Untold
                    }
                }
            } else if undeclared_test_file(
                &file,
                &self.scope.declared,
                listed_as(&case, &file, runners.runner(&config.kind)),
            ) {
                undeclared.insert(file.clone());
                FileKind::Undeclared
            } else if self.scope.declared.contains_key(&file) {
                FileKind::Declared
            } else {
                FileKind::Product
            };
            let path = id_path(&case);
            let listed_in = configs.iter().filter(|c| c.name == config.name).flat_map(|c| c.roots.iter().map(|r| &r.path))
                .filter(|target| within(std::slice::from_ref(*target), &path) || path.ends_with('/') && within(&[path.trim_end_matches('/').to_string()], target))
                .max_by_key(|target| target.len()).cloned();
            let Some(target) = listed_in else { continue };
            self.listed.entry(format!("{}:{target}", config.name)).or_default().push(Listed { case, file, kind, holder });
        }
        if !unplaced.is_empty() {
            report.findings.push(format!(
                "Ting could not place {} listed tests in a file; each belongs to its test target as a whole and runs when \
                 any file the target is built from changes (ruling 81). The cause is Ting's index, not the repository.", unplaced.len()
            ));
        }
        report.findings.extend(untold);
        let mut quiet = 0;
        for file in undeclared.iter().filter(|f| self.scope.admits(f, None)) {
            if undeclared_levels(&self.scope.tree, self.scope.zone_of(file).as_deref()).is_empty() {
                report.findings.push(format!("{file} declares no level and lies in no zone, and jin.toml's levels have no level \
                    above the zones, so it has no level to run at and is left out."));
            } else if !self.scope.touches(file) {
                quiet += 1;
            }
        }
        self.scope.undeclared.extend(undeclared);
        if quiet > 0 {
            report.findings.push(format!("{quiet} test files declare no level; the change does not reach them."));
        }
        report.findings.extend(self.empty_declared());
        Ok(())
    }
}
