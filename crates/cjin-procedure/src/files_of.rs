use crate::prove::Run;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn files_of(&self) -> BTreeMap<&str, &str> {
        self.listed.values().flatten().map(|l| (l.case.id.as_str(), l.file.as_str())).collect()
    }
}
