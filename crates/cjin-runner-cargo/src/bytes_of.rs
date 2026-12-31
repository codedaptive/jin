use super::Cargo;

impl Cargo<'_> {
    pub(super) fn bytes_of(&self, name: &str) -> Option<Vec<u8>> {
        match self.file_bytes {
            Some(read) => read(name),
            None => std::fs::read(self.ctx.evaluator.top().join(name)).ok(),
        }
    }
}
