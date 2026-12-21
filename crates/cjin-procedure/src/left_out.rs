use crate::cases::FileKind;
use crate::prove::Run;
use cjin_nodes::ROOT;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn left_out(&self, id: &str) -> (usize, usize) {
        let mut tests = BTreeSet::new();
        let mut files = BTreeSet::new();
        for listed in self.listed.values().flatten() {
            let Some(file) = (if listed.kind == FileKind::Untold { Some(listed.file.as_str()) } else { listed.undeclared_file(&self.scope) }) else { continue };
            if !cjin_nodes::undeclared_levels(&self.scope.tree, self.scope.zone_of(file).as_deref()).is_empty() {
                continue;
            }
            if id == ROOT || crate::scope::within(&self.scope.node(id).paths, file) {
                tests.insert(&listed.case.id);
                files.insert(file);
            }
        }
        (tests.len(), files.len())
    }
}
