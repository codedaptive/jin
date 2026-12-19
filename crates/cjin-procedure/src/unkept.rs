use crate::prove::{Decision, Run};
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn unkept(&self, unlistable: &BTreeMap<(String, String), String>) -> Result<Vec<String>, String> {
        if self.scope.wide.is_some() {
            return Ok(Vec::new());
        }
        let mut sources = BTreeSet::new();
        for key in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(key) else { continue };
            if unlistable.contains_key(key) {
                continue;
            }
            for (runner, _, target) in self.needed(&key.0, picked)? {
                sources.insert(format!("{runner}:{target}"));
            }
        }
        let mut lines = Vec::new();
        for source in sources {
            if self.world.store.inventories_of(&source).map_err(|e| format!("4:{e}"))?.is_empty()
                && self.listing_failed(&source)?.is_none()
            {
                lines.push(format!("{source}: its tests are not yet known: no listing of it is kept. prove lists it first, then decides whether the run goes wide."));
            }
        }
        Ok(lines)
    }
}
