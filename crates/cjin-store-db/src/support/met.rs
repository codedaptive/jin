use crate::calls::unmet::Unmet;
use crate::Database;

impl Database {
    pub(super) fn met<T>(&self, read: Result<T, Unmet>) -> Option<T> {
        read.map_err(|unmet| self.meet(vec![unmet])).ok()
    }
}
