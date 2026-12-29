use crate::cases::FileKind;
use crate::prove::Run;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn left_out(&self, id: &str) -> (usize, usize) {
        let mut tests = BTreeSet::new();
        let mut files = BTreeSet::new();
        let inside = crate::place_cover::place_cover(id, &self.scope.node(id).paths);
        for listed in self.listed.values().flatten() {
            let file = match listed.kind {
                FileKind::Untold => listed.file.as_str(),
                _ => match listed.undeclared_file(&self.scope) {
                    Some(file) => file,
                    None => continue,
                },
            };
            if inside(file) && cjin_nodes::undeclared_levels(&self.scope.tree, self.scope.zone_of(file).as_deref()).is_empty() {
                tests.insert(&listed.case.id);
                files.insert(file);
            }
        }
        (tests.len(), files.len())
    }
}
