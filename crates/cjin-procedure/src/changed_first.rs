use crate::changed_files::changed_files;
use crate::changed_tests::changed_tests;
use crate::prove::Run;
use cjin_nodes::ROOT;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn changed_first(&self, nodes: &[(String, Vec<String>)]) -> Vec<(String, Vec<String>)> {
        let mut ordered = nodes.to_vec();
        if self.scope.wide.is_none() {
            return ordered;
        }
        let files = self.files_of();
        let tested: BTreeSet<&str> = self.prepared.iter()
            .filter(|(_, stored)| !changed_tests(&self.scope, &stored.to_run, &files).is_empty())
            .map(|((id, _), _)| id.as_str()).collect();
        let holding: BTreeSet<String> = changed_files(&self.scope).into_iter().filter_map(|file| self.scope.zone_of(file)).collect();
        ordered.sort_by_key(|(id, _)| match id {
            _ if id == ROOT => 3,
            _ if tested.contains(id.as_str()) => 0,
            _ if holding.contains(id) => 1,
            _ => 2,
        });
        ordered
    }
}
