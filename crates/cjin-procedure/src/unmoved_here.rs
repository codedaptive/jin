use crate::current_declared::current_declared;
use crate::declaration_edits::declaration_edits;
use crate::declared_levels::declared_levels;
use crate::placed_at::placed_at;
use crate::scope::Scope;
use crate::{Declared, World};
use std::collections::{BTreeMap, BTreeSet};

impl Scope {
    pub(crate) fn unmoved_here(&self, world: &World, id: &str, level: &str, edited: Vec<(String, String, String)>)
        -> Result<BTreeSet<String>, cjin_runner::RunFault> {
        let edits = declaration_edits(world.repo, world.top, &world.config.runners, &edited)?;
        let mut same: BTreeSet<String> = edits.iter().filter(|(_, moved)| !**moved).map(|(file, _)| file.clone()).collect();
        let moved: Vec<&String> = edits.iter().filter(|(_, moved)| **moved).map(|(file, _)| file).collect();
        if moved.is_empty() {
            return Ok(same);
        }
        let states: BTreeMap<_, _> = edited.into_iter().map(|(file, then, now)| (file, (then, now))).collect();
        let then = declared_levels(world.repo, world.top, &world.config.levels,
            &moved.iter().map(|f| ((*f).clone(), states[*f].0.clone())).collect())?;
        let now = current_declared(world.repo, world.top, &world.config.levels,
            &moved.iter().map(|f| ((*f).clone(), states[*f].1.clone())).collect())?;
        let here = |file: &str, declared: Option<&Declared>| {
            placed_at(&self.tree, file, declared.unwrap_or(&Declared::Undeclared), (id, level))
        };
        same.extend(moved.into_iter().filter(|f| here(f, then.get(*f)) || !here(f, now.get(*f))).cloned());
        Ok(same)
    }
}
