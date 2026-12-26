use crate::Database;

impl Database {
    pub fn with_build(mut self, build: Option<String>) -> Database {
        self.7 = build;
        self
    }
}
