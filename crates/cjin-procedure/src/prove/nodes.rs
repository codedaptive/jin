use super::Run;
use cjin_nodes::ROOT;

impl Run<'_> {
    pub(super) fn nodes(&self) -> Vec<(String, Vec<String>)> {
        let mut nodes: Vec<(String, Vec<String>)> = self.scope.zones.iter().map(|z| (z.clone(), self.scope.zone_levels.clone())).collect();
        if self.scope.root {
            nodes.push((ROOT.to_string(), self.scope.repo_levels.clone()));
        }
        nodes
    }
}
