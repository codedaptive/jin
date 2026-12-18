use crate::code_zones::code_zones;
use crate::scope::Scope;
use cjin_nodes::ROOT;
use std::collections::BTreeMap;

impl Scope {
    pub(crate) fn code_inputs(&self, id: &str) -> (Vec<String>, BTreeMap<String, String>) {
        let state = |file: &String| (file.clone(), self.states.file(file).to_string());
        if id == ROOT {
            return (vec![String::new()], self.node(id).files.iter().map(state).collect());
        }
        let mut paths = Vec::new();
        let mut files = BTreeMap::new();
        for zone in code_zones(id, &self.shared) {
            let node = self.node(&zone);
            paths.extend_from_slice(&node.paths);
            files.extend(node.files.iter().map(state));
        }
        (paths, files)
    }
}
