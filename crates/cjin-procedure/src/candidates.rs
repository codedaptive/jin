use crate::scope::Scope;
use crate::Ask;
use std::collections::BTreeSet;

impl Scope {
    pub(crate) fn candidates(&self, ask: &Ask, reached: &BTreeSet<String>) -> Vec<String> {
        let Some(name) = &ask.zone else {
            return self.tree.root().children.clone();
        };
        let id = format!("zone:{name}");
        if ask.full || !self.shared.contains(&id) {
            return vec![id];
        }
        if self.wide.is_some() {
            return self.tree.root().children.clone();
        }
        self.tree.root().children.iter().filter(|zone| **zone == id || reached.contains(*zone)).cloned().collect()
    }
}
