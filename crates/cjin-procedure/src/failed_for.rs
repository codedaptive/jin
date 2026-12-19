use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn failed_for(&self, id: &str, level: &str) -> Option<&String> {
        self.wants.get(&(id.to_string(), level.to_string()))?.iter()
            .find(|source| self.failed.contains(*source) || self.bounded.contains(*source))
    }
}
