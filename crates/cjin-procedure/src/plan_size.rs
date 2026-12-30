use super::Size;
use crate::prove::{Decision, Run};
use crate::spare::listed_tests;
use crate::stored::stored;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn plan_size(&self, report: &cjin_report::Report, failed: &crate::failed_roots::FailedRoots) -> Result<String, cjin_runner::RunFault> {
        let world = self.world;
        let mut size = Size::default();
        let none = BTreeMap::new();
        for node @ (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(node) else { continue };
            let failed = failed.get(node).unwrap_or(&none);
            let stood_in = |pick: &str| crate::stood_in::stood_in(&world.config.runners, failed, &self.scope.answering, pick);
            size.unknown.extend(failed.keys().cloned());
            let mut tests: BTreeMap<String, Vec<String>> = BTreeMap::new();
            if let Some(all) = &picked.all {
                match self.current_tests(id, level, picked)? {
                    Some(known) => {
                        for test in known.into_iter().filter(|test| !stood_in(test)) {
                            tests.entry(test).or_insert_with(|| vec![all.clone()]);
                        }
                    }
                    None => {
                        size.unknown.insert(format!("{id} {level}"));
                    }
                }
            }
            let mut doubtful = BTreeSet::new();
            for (file, why) in picked.files.iter().chain(&picked.uncertain).filter(|(file, _)| !stood_in(file)) {
                let Some(known) = listed_tests(world, &self.scope, id, file, picked, self.ask.include_ignored)? else {
                    size.unknown.insert(file.clone());
                    continue;
                };
                for test in known {
                    if !picked.files.contains_key(file) && !tests.contains_key(&test) {
                        doubtful.insert(test.clone());
                    }
                    tests.entry(test).or_insert_with(|| why.clone());
                }
            }
            for (test, why) in picked.ids.iter().filter(|(test, _)| !stood_in(test)) {
                doubtful.remove(test);
                tests.entry(test.clone()).or_insert_with(|| why.clone());
            }
            if picked.all.is_some() {
                doubtful.clear();
            }
            let mut cases = Vec::new();
            let mut files = BTreeMap::new();
            for (test, why) in tests {
                let Some(case) = world.config.runners.iter().find_map(|runner| TestCase::parse(&test, runner)) else { continue };
                let file = crate::write::file_of(world, &test)?.unwrap_or_default();
                files.insert(test.clone(), file);
                cases.push((case, why));
            }
            let changed = self.scope.changed.get(&(id.clone(), level.clone())).cloned().unwrap_or_default();
            let mut judged = stored(world, &self.scope, id, level, &changed, cases, &files)?;
            crate::spare::spare(world, &mut judged, &doubtful, &changed.files)?;
            self.add_size(&mut size, node, &judged, |test| files.get(test).map(String::as_str))?;
        }
        self.size_line(size, true, report.wide.as_deref())
    }

    fn current_tests(&self, id: &str, level: &str, picked: &crate::selection::Selection) -> Result<Option<BTreeSet<String>>, cjin_runner::RunFault> {
        let world = self.world;
        let current = |row: &cjin_rows::Row| world.rows.current(row);
        let mut known = BTreeSet::new();
        for runner in &world.config.runners {
            for root in runner.roots.iter().filter(|root| self.scope.overlaps(id, &root.path))
                .filter(|root| crate::failed_root::failed_root(runner, &root.path).is_none())
            {
                let sources: BTreeSet<String> = crate::cases::targets(&self.scope, id, runner, &root.path, picked).0.into_iter().collect();
                for source in sources {
                    let Some(inventory) = cjin_discovery::matching_listing(world.store, &cjin_cases::source_key(&runner.name, &source), &current)? else {
                        return Ok(None);
                    };
                    for test in inventory.tests.into_iter().chain(inventory.ignored.into_iter().filter(|_| self.ask.include_ignored)) {
                        let Some(file) = crate::owner_file::owner_file(world, &test)? else { continue };
                        if self.scope.owns(id, level, &file) || self.scope.owns_product(id, level, &file) {
                            known.insert(test);
                        }
                    }
                }
            }
        }
        Ok(Some(known))
    }
}
