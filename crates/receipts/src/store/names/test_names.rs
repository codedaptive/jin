use crate::scrub::scrub_test_name;
use crate::test_names::test_list_hash;

use super::Store;

impl Store {
    /// The test names of receipt `id`, read from its run's full results (`results(id)`), for a receipt kept only in
    /// the store, whose list file is not in `validation/jin/`. Each entry's `name` goes through
    /// `scrub_test_name`; the names come back sorted, each once, the same list `publish_staged` was given. `None` when the
    /// receipt is not in the index (or `id` is malformed), when its results are missing or not JSON, when they are not
    /// an array or an entry has no string `name`, and when the names do not hash to the receipt's `tests.list`.
    pub fn test_names(&self, id: &str) -> Option<Vec<String>> {
        let list = self.receipt(id)?.receipt.tests.list;
        let mut names = self
            .results(id)?
            .as_array()?
            .iter()
            .map(|entry| entry.get("name")?.as_str().map(scrub_test_name))
            .collect::<Option<Vec<String>>>()?;
        names.sort();
        names.dedup();
        (test_list_hash(&names) == list).then_some(names)
    }
}
