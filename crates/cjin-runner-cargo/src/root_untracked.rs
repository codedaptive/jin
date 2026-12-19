use super::{units_untracked::UnitsUntracked, root_untracked_reachable::root_untracked_reachable};
use std::collections::BTreeSet;
use std::path::Path;

impl UnitsUntracked {
    pub(super) fn for_root(&self, manifest: &Path) -> Option<(String, BTreeSet<String>)> {
        let roots = self.manifests.iter().enumerate()
            .filter_map(|(i, path)| (path == manifest).then_some(i));
        let mut files = BTreeSet::new();
        let mut message = None;
        for i in root_untracked_reachable(roots, &self.edges) {
            if let Some((file, reader)) = self.files[i].first_key_value() {
                message.get_or_insert_with(|| cjin_execution::untracked_read(reader, file));
                files.extend(self.files[i].keys().cloned());
            }
        }
        message.map(|reason| (reason, files))
    }
}

#[cfg(test)]
#[path = "root_untracked_tests.rs"]
mod tests;
