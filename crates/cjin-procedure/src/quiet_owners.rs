use crate::current_declared::current_declared;
use crate::owner_file::owner_file;
use crate::runs_at::runs_at;
use crate::scope::Scope;
use crate::{Declared, World};
use cjin_rows::ABSENT;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

impl Scope {
    pub(crate) fn read_quiet_owners(
        &mut self, world: &World, unsettled: BTreeSet<String>,
    ) -> Result<BTreeSet<String>, RunFault> {
        let mut kept = BTreeSet::new();
        let mut pending = Vec::new();
        let mut states = BTreeMap::new();
        for test in unsettled {
            let Some(file) = owner_file(world, &test)?.filter(|file| {
                !file.ends_with('/') && self.zone_of(file).is_some_and(|zone| !self.zones.contains(&zone))
            }) else {
                kept.insert(test);
                continue;
            };
            let state = self.states.file(&file);
            if state == ABSENT || self.elsewhere.contains(&file) {
                continue;
            }
            if self.declared.contains_key(&file) {
                kept.insert(test);
                continue;
            }
            states.entry(file.clone()).or_insert_with(|| state.to_string());
            pending.push((test, file));
        }
        self.read_quiet_declarations(world, &states)?;
        kept.extend(pending.into_iter().filter(|(_, file)| !self.elsewhere.contains(file)).map(|(test, _)| test));
        Ok(kept)
    }

    fn read_quiet_declarations(&mut self, world: &World, states: &BTreeMap<String, String>) -> Result<(), RunFault> {
        for (file, declared) in current_declared(world.repo, world.top, &world.config.levels, states)? {
            let Declared::Listed(ref word) = declared else { continue };
            if self.admits(&file, Some(word)) && runs_at(&self.tree, &file, &declared) {
                self.declared.insert(file, word.clone());
            } else {
                self.elsewhere.insert(file);
            }
        }
        Ok(())
    }
}
