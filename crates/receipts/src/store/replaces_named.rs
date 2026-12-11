use super::Store;

impl Store {
    pub(crate) fn replaces_named(&self, id: &str) -> Vec<String> {
        self.index.replaces.get(id).cloned().unwrap_or_default()
    }
}
