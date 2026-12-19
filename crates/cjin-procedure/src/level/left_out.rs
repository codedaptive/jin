use crate::prove::Run;
use cjin_nodes::ROOT;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(super) fn left_out(&self, id: &str) -> (usize, usize) {
        let mut tests = BTreeSet::new();
        let mut files = BTreeSet::new();
        for listed in self.listed.values().flatten().filter(|l| {
            l.kind == crate::cases::FileKind::Untold || l.kind == crate::cases::FileKind::Undeclared
                && cjin_nodes::undeclared_levels(&self.scope.tree, self.scope.zone_of(&l.file).as_deref()).is_empty()
        }) {
            if id == ROOT || crate::scope::within(&self.scope.node(id).paths, &listed.file) {
                tests.insert(&listed.case.id);
                files.insert(&listed.file);
            }
        }
        (tests.len(), files.len())
    }
}
