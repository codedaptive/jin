use crate::scope::Scope;
use crate::{Ask, World};
use cjin_nodes::ROOT;
use std::collections::{BTreeMap, BTreeSet};

impl Scope {
    pub(crate) fn code_inputs(&self, id: &str) -> (Vec<String>, BTreeMap<String, String>) {
        let node = self.node(id);
        let mut paths = if id == ROOT { vec![String::new()] } else { node.paths.clone() };
        let state = |file: &String| (file.clone(), self.states.file(file).to_string());
        let mut files: BTreeMap<_, _> = node.files.iter().map(state).collect();
        if id != ROOT {
            for shared in self.shared.iter().filter(|other| *other != id) {
                let zone = self.node(shared);
                paths.extend_from_slice(&zone.paths);
                files.extend(zone.files.iter().map(state));
            }
        }
        (paths, files)
    }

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
        world.ting.check_fresh().map_err(|e| Self::fresh_error(world.top, e))?;
        let reach = world.ting.reach(&files).map_err(|e| format!("3:{e}"))?;
        crate::usable::usable(world.top, &reach, &self.left_out)?;
        Ok(reach.tests.keys().filter_map(|test| self.zone_of(test)).collect())
    }

    pub(crate) fn candidates(&self, ask: &Ask, reached: &BTreeSet<String>) -> Vec<String> {
        let Some(name) = &ask.zone else {
            return self.tree.root().children.clone();
        };
        let id = format!("zone:{name}");
        if ask.full || !self.shared.contains(&id) {
            return vec![id];
        }
        self.tree.root().children.iter().filter(|zone| **zone == id || reached.contains(*zone)).cloned().collect()
    }
}
