use crate::Database;

impl Database {
    pub fn with_kinds(mut self, kinds: cjin_store::RunnerKinds) -> Database {
        self.8 = kinds;
        self
    }
}
