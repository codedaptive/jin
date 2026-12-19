use super::Cargo;

impl Cargo<'_> {
    pub fn with_base(mut self, base: Option<String>) -> Self {
        self.base = base;
        self
    }
}
