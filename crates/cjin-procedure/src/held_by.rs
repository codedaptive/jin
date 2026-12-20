use crate::current_declared::current_declared;
use crate::held_holder::held_holder;
use crate::scope::Scope;
use crate::{Declared, Known, World};
use std::collections::BTreeSet;

impl Scope {
    pub(crate) fn held_by(
        &mut self, world: &World, holder: Option<String>, listed: impl Fn(&str) -> Known, held: &mut BTreeSet<String>,
    ) -> Result<Option<String>, String> {
        let Some(file) = holder.as_deref().filter(|file| !self.declared.contains_key(*file) && !held.contains(*file)) else {
            return Ok(held_holder(holder, &self.declared, listed, &Declared::Undeclared, &[], held).0);
        };
        let own = current_declared(world, &[(file.to_string(), self.states.file(file).to_string())].into())?
            .remove(file).unwrap_or(Declared::Undeclared);
        let level = match &own { Declared::Listed(word) => Some(word.as_str()), _ => None };
        let runs = cjin_nodes::effective_levels(&self.tree, level, self.zone_of(file).as_deref());
        let file = file.to_string();
        let (kept, at) = held_holder(holder, &self.declared, listed, &own, &runs, held);
        if let Some(word) = at.filter(|word| self.admits(&file, Some(word))) {
            self.declared.insert(file, word);
        }
        Ok(kept)
    }
}
