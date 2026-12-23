use crate::prove::Run;
use crate::unlistable_nodes::unlistable_nodes;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn listing_failures<'a>(
        &self, nodes: impl IntoIterator<Item = &'a str>,
    ) -> Result<BTreeMap<String, Vec<(String, String)>>, String> {
        unlistable_nodes(
            self.world.store, &self.scope.states, &self.scope.left_out, &self.scope.left_out_folders,
            &crate::split_roots::split_roots(&self.world.config.runners, &self.scope.left_out, &self.scope.left_out_folders).0,
            nodes, &|id, root| self.scope.overlaps(id, root), &self.skipped_listings,
        )
    }
}
