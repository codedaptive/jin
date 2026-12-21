use crate::prove::Run;
use crate::select::Selection;
use crate::targets::targets;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn inventory_files(&self, id: &str) -> Result<(BTreeMap<String, String>, bool), String> {
        let mut covered = true;
        let mut files = BTreeMap::new();
        let all = Selection { all: Some(String::new()), ..Selection::default() };
        for runner in &self.world.config.runners {
            for root in &runner.roots {
                let (present, left) = targets(&self.scope, id, runner, &root.path, &all);
                covered &= left.is_empty();
                for target in present {
                    let source = format!("{}:{target}", runner.name);
                    if self.listed.contains_key(&source) { continue; }
                    let Some(inventory) = cjin_discovery::matching_inventory(self.world.store, &source, &|row| self.world.rows.current(row))
                        .map_err(|e| format!("4:{e}"))? else {
                        covered = false;
                        continue;
                    };
                    for test in inventory.tests {
                        let Some(file) = crate::write::file_of(self.world, &test)? else {
                            covered = false;
                            continue;
                        };
                        files.entry(test).or_insert(file);
                    }
                }
            }
        }
        Ok((files, covered))
    }
}
