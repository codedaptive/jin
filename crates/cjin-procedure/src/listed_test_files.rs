use crate::{listed_as, Known, World};
use cjin_cases::{path_within, RunnerConfig, TestCase};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct ListedTestFiles {
    pub members: BTreeSet<String>,
    pub answered: BTreeSet<String>,
}

impl ListedTestFiles {
    pub fn lookup(world: &World, files: &BTreeSet<String>) -> Result<Self, String> {
        let mut listed = Self::default();
        for config in &world.config.runners {
            let mut sources = BTreeMap::new();
            for file in files {
                let paths = config.roots.iter().filter(|root| path_within(&root.path, file))
                    .flat_map(|root| ancestors(&root.path, file));
                for path in paths {
                    if !sources.contains_key(path) {
                        let source = format!("{}:{path}", config.name);
                        sources.insert(path, inventory_members(world, config, &source, files)?);
                    }
                    let Some(members) = &sources[path] else { continue };
                    listed.answered.insert(file.clone());
                    if members.contains(file) {
                        listed.members.insert(file.clone());
                    }
                }
            }
        }
        Ok(listed)
    }

    pub fn place<'a>(
        members: &mut BTreeSet<String>, runner: &dyn cjin_runner::Runner, case: &TestCase,
        file: &str, files: impl Iterator<Item = &'a String>,
    ) -> Known {
        if let Some(folder) = file.strip_suffix('/') {
            members.extend(files.filter(|f| path_within(folder, f) && runner.may_hold(case, f) != Some(false)).cloned());
            return Known::NoTest;
        }
        let known = listed_as(case, file, runner);
        if known == Known::Test {
            members.insert(file.to_string());
        }
        known
    }

    pub fn possible(&self, file: &str) -> bool {
        self.members.contains(file) || !self.answered.contains(file)
    }
}

fn ancestors<'a>(root: &'a str, file: &'a str) -> impl Iterator<Item = &'a str> {
    std::iter::once(root).chain(file.match_indices('/').map(|(i, _)| &file[..i])
        .chain(std::iter::once(file)).filter(|path| path.len() > root.len()))
}

fn inventory_members(world: &World, config: &RunnerConfig, source: &str, files: &BTreeSet<String>) -> Result<Option<BTreeSet<String>>, String> {
    let Some(inventory) = cjin_discovery::matching_inventory(world.store, source, &|row| world.rows.current(row))? else {
        return Ok(None);
    };
    let runner = world.runners.runner(&config.kind);
    let mut members = BTreeSet::new();
    for id in inventory.tests.iter().chain(&inventory.ignored) {
        let Some(case) = TestCase::parse(id, config) else { continue };
        let file = runner.file_of(&case)?;
        ListedTestFiles::place(&mut members, runner, &case, &file, files.iter());
    }
    Ok(Some(members))
}
