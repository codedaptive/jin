use crate::cases::FileKind;
use crate::prove::Run;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn redeclare(&mut self, undeclared: &mut BTreeSet<String>) {
        let declared = &self.scope.declared;
        undeclared.retain(|file| !declared.contains_key(file));
        for listed in self.listed.values_mut().flatten() {
            if listed.kind == FileKind::Undeclared && declared.contains_key(&listed.file) {
                listed.kind = FileKind::Declared;
            }
        }
    }
}
