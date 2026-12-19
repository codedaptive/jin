use crate::prove::Run;
use crate::select::Selection;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn unanswered_roots(&self, id: &str, picked: &Selection) -> Result<Vec<String>, String> {
        let sources: BTreeSet<_> = self.needed(id, picked)?.into_iter()
            .map(|(runner, root, _)| format!("{runner}:{root}")).collect();
        let mut unanswered = Vec::new();
        for source in sources {
            if cjin_discovery::matching_inventory(
                self.world.store, &source, &|row| self.world.rows.current(row),
            ).map_err(|e| format!("4:{e}"))?.is_none() {
                unanswered.push(source);
            }
        }
        Ok(unanswered)
    }
}
