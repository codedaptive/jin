use super::Cargo;

impl<'a> Cargo<'a> {
    pub(crate) fn with_file_bytes(mut self, f: &'a (dyn Fn(&str) -> Option<Vec<u8>> + Sync)) -> Self {
        self.file_bytes = Some(f);
        self
    }
}
