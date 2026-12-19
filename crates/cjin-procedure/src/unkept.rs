use crate::prove::Run;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn unkept(&self, sources: BTreeSet<String>) -> Result<Vec<String>, String> {
        if self.scope.wide.is_some() {
            return Ok(Vec::new());
        }
        let mut lines = Vec::new();
        for source in sources {
            if self.world.store.inventories_of(&source).map_err(|e| format!("4:{e}"))?.is_empty() {
                lines.push(format!("{source}: its tests are not yet known: no listing of it is kept. prove lists it first, then decides whether the run goes wide."));
            }
        }
        Ok(lines)
    }
}
