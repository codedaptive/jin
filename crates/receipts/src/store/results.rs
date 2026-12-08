use serde_json::Value;

use super::is_receipt_id;
use super::layout::RESULTS;
use super::Store;

impl Store {
    /// The full results of run `id`: `.jin/results/<id>.json` exactly as `publish_staged` wrote them (spec s7). Their
    /// shape is the caller's own (cli writes one object per test: name, outcome, place, message), so `ccjin show
    /// --tests` can list the tests of a receipt kept only in the store. `None` when `id` is not a receipt id's form
    /// (it is never joined into a path, so it cannot reach a file outside `results/`), and when the file is missing
    /// or is not JSON.
    pub fn results(&self, id: &str) -> Option<Value> {
        if !is_receipt_id(id) {
            return None;
        }
        let bytes = std::fs::read(self.base.join(RESULTS).join(format!("{id}.json"))).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}
