use crate::prove::Run;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn undeclared_cases(&self) -> BTreeSet<String> {
        self.listed.values().flatten()
            .filter(|l| l.undeclared_file(&self.scope).is_some_and(|file| self.scope.undeclared.contains(file)))
            .map(|l| l.case.id.clone()).collect()
    }
}
