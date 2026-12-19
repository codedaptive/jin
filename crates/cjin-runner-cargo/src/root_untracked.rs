use super::{units_untracked::UnitsUntracked, root_untracked_reachable::root_untracked_reachable};
use std::collections::BTreeSet;
use std::path::Path;

impl UnitsUntracked {
    pub(super) fn for_root(&self, manifest: &Path) -> BTreeSet<String> {
        let roots = self.manifests.iter().enumerate()
            .filter_map(|(i, path)| (path == manifest).then_some(i));
        root_untracked_reachable(roots, &self.edges).into_iter()
            .flat_map(|i| self.files[i].keys().cloned()).collect()
    }
}

#[cfg(test)]
#[path = "root_untracked_tests.rs"]
mod tests;
