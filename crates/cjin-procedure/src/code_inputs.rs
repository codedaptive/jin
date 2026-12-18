use crate::scope::Scope;
use cjin_nodes::ROOT;
use std::collections::BTreeMap;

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
}
