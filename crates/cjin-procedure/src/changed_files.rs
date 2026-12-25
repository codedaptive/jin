use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn changed_files(&self, id: &str, level: &str) -> &[String] {
        self.scope.changed.get(&(id.to_string(), level.to_string())).map(|c| c.files.as_slice()).unwrap_or_default()
    }
}
