use crate::prove::Run;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn undeclared_cases(&self) -> BTreeMap<String, String> {
        self.listed.values().flatten().filter_map(|listed| {
            let file = listed.undeclared_file(&self.scope).filter(|file| self.scope.undeclared.contains(*file))?;
            Some((listed.case.id.clone(), file.to_string()))
        }).collect()
    }
}
