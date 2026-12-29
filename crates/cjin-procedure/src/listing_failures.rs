use crate::prove::Run;
use crate::unlistable_nodes::unlistable_nodes;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn listing_failures<'a>(
        &self, nodes: impl IntoIterator<Item = &'a str>,
    ) -> Result<BTreeMap<String, Vec<(String, String)>>, String> {
        let ids: Vec<&str> = nodes.into_iter().collect();
        let mut failures = unlistable_nodes(
            self.world.store, &|row: &cjin_rows::Row| self.world.rows.current(row), &self.world.config.runners,
            &crate::split_roots::split_roots(&self.world.config.runners, &self.scope.left_out, &self.scope.left_out_folders).0,
            ids.iter().copied(), &|id, root| self.scope.overlaps(id, root),
            &|id, runner, root| crate::node_parts::node_parts(&self.scope.tree, id, runner, root), &self.skipped_listings,
        )?;
        for id in ids {
            for (source, why) in &self.unkept_listings {
                if crate::path_of::path_of(source).is_some_and(|path| self.scope.overlaps(id, path)) {
                    failures.entry(id.to_owned()).or_default().push((source.clone(), why.clone()));
                }
            }
        }
        Ok(failures)
    }
}
