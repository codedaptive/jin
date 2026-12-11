use crate::directory::read_test_list;

use super::Store;

impl Store {
    pub fn listed_test_names(&self, id: &str) -> Option<Vec<String>> {
        let stored = self.receipt(id)?;
        read_test_list(&self.root, &stored.receipt.check.id, &stored.receipt.tests.list)
            .or_else(|| self.test_names(id))
    }
}
