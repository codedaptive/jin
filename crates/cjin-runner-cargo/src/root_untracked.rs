use super::{units_untracked::UnitsUntracked, untracked::Untracked};
use std::collections::{BTreeSet, VecDeque};
use std::path::Path;

impl UnitsUntracked {
    pub(super) fn for_root(&self, manifest: &Path) -> Option<Untracked> {
        let mut pending: VecDeque<_> = self.manifests.iter().enumerate()
            .filter_map(|(i, path)| (path == manifest).then_some(i)).collect();
        let mut reached = BTreeSet::new();
        let mut files = BTreeSet::new();
        let mut message = None;
        while let Some(i) = pending.pop_front() {
            if !reached.insert(i) {
                continue;
            }
            pending.extend(&self.edges[i]);
            if let Some(file) = self.files[i].first() {
                message.get_or_insert_with(|| cjin_execution::untracked_read(&self.packages[i], file));
                files.extend(self.files[i].iter().cloned());
            }
        }
        message.map(|reason| (reason, files))
    }
}

#[cfg(test)]
#[path = "root_untracked_tests.rs"]
mod tests;
