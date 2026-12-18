use crate::scope::Scope;
use crate::World;
use std::collections::BTreeSet;

impl Scope {
    pub(crate) fn shared_reach(&self, world: &World) -> Result<BTreeSet<String>, String> {
        if self.shared.is_empty() {
            return Ok(BTreeSet::new());
        }
        let files: Vec<String> = self.moved.iter()
            .filter(|file| self.zone_of(file).is_some_and(|id| self.shared.contains(&id)))
            .cloned().collect();
        if files.is_empty() {
            return Ok(BTreeSet::new());
        }
        world.ting.check_fresh().map_err(|e| crate::fresh_error::fresh_error(world.top, e))?;
        let reach = world.ting.reach(&files).map_err(|e| format!("3:{e}"))?;
        crate::usable::usable(world.top, &reach, &self.left_out)?;
        Ok(reach.tests.keys().filter_map(|test| self.zone_of(test)).collect())
    }
}
