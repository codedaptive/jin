use crate::current_declared::current_declared;
use crate::declared_levels::declared_levels;
use crate::scope::Scope;
use crate::{Declared, World};
use std::collections::{BTreeMap, BTreeSet};

impl Scope {
    pub(crate) fn unmoved_here(&self, world: &World, id: &str, level: &str, edited: Vec<(String, String, String)>)
        -> Result<BTreeSet<String>, String> {
        let states: BTreeMap<String, (String, String)> = edited.iter().map(|(f, then, now)| (f.clone(), (then.clone(), now.clone()))).collect();
        let edits = self.declaration_edits(world, edited)?;
        let mut same: BTreeSet<String> = edits.iter().filter(|(_, moved)| !**moved).map(|(file, _)| file.clone()).collect();
        let moved: Vec<&String> = edits.iter().filter(|(_, moved)| **moved).map(|(file, _)| file).collect();
        if moved.is_empty() {
            return Ok(same);
        }
        let then = declared_levels(world, &moved.iter().map(|f| ((*f).clone(), states[*f].0.clone())).collect())?;
        let now = current_declared(world, &moved.iter().map(|f| ((*f).clone(), states[*f].1.clone())).collect())?;
        same.extend(moved.into_iter().filter(|f| places(self, id, level, f, then.get(*f)) && places(self, id, level, f, now.get(*f))).cloned());
        Ok(same)
    }
}

fn places(scope: &Scope, id: &str, level: &str, file: &str, declared: Option<&Declared>) -> bool {
    match declared {
        Some(Declared::Listed(word)) => word == level && scope.tree.owner(file, level).is_ok_and(|owner| owner.id == id),
        _ => cjin_nodes::undeclared_levels(&scope.tree, scope.zone_of(file).as_deref()).iter().any(|(node, word)| node == id && word == level),
    }
}
