use super::ListedTestFiles;
use crate::World;
use cjin_cases::{path_within, RunnerConfig, TestCase, ToolFault};
use std::collections::{BTreeMap, BTreeSet};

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
                    let Some(found) = &sources[path] else { continue };
                    listed.answered.insert(file.clone());
                    if found.candidates.contains(file) {
                        listed.candidates.insert(file.clone());
                    }
                    if found.products.contains(file) {
                        listed.products.insert(file.clone());
                    }
                    if found.members.contains(file) {
                        listed.members.insert(file.clone());
                    }
                }
            }
            for mut found in sources.into_values().flatten() {
                listed.holders.append(&mut found.holders);
            }
        }
        Ok(listed)
    }
}

fn ancestors<'a>(root: &'a str, file: &'a str) -> impl Iterator<Item = &'a str> {
    std::iter::once(root).chain(file.match_indices('/').map(|(i, _)| &file[..i])
        .chain(std::iter::once(file)).filter(|path| path.len() > root.len()))
}

fn inventory_members(world: &World, config: &RunnerConfig, source: &str, files: &BTreeSet<String>) -> Result<Option<ListedTestFiles>, String> {
    let Some(inventory) = cjin_discovery::matching_inventory(world.store, source, &|row| world.rows.current(row))? else {
        return Ok(None);
    };
    let runner = world.runners.runner(&config.kind);
    let mut listed = ListedTestFiles::default();
    for id in inventory.tests.iter().chain(&inventory.ignored) {
        let Some(case) = TestCase::parse(id, config) else { continue };
        let file = runner.file_of(&case).map_err(|error| {
            if cjin_runner::ended_by_stop(&error) || cjin_runner::at_bound(&error) || ToolFault::from_text(&error).is_some() {
                return error;
            }
            ToolFault::internal().error(error.strip_prefix("4:").or_else(|| error.strip_prefix("3:")).unwrap_or(&error))
        })?;
        listed.place(runner, &case, &file, files.iter());
    }
    Ok(Some(listed))
}
