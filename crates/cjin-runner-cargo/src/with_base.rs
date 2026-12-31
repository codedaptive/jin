use super::Cargo;

impl Cargo<'_> {
    pub fn with_base(mut self, commit: Option<String>) -> Self {
        self.commit = commit;
        self
    }
}
