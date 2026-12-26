use crate::Memory;

impl Memory {
    pub fn with_build(mut self, build: Option<String>) -> Memory {
        self.7 = build;
        self
    }
}
