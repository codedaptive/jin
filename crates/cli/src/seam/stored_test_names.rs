//! stored_test_names: the test names of a receipt kept only in the store, read from its run's results.
use serde_json::Value;

/// The test names in `results`, the run's results as `receipt_from_run` publishes them (an array of objects, each
/// with its raw `name`), each passed through `receipts::scrub_test_name`, sorted and each once, as the shared list
/// file `receipts::test_list_text` holds them, so a store answer prints the same as a shared one. `None` when
/// `results` is not an array, an entry is not an object with a string `name`, or the names do not hash to `list`,
/// the receipt's `tests.list`: names that are not the receipt's are not its names, so its tests stay not here.
pub(crate) fn stored_test_names(results: &Value, list: &str) -> Option<Vec<String>> {
    let mut names = results
        .as_array()?
        .iter()
        .map(|entry| entry.get("name")?.as_str().map(receipts::scrub_test_name))
        .collect::<Option<Vec<String>>>()?;
    names.sort();
    names.dedup();
    (receipts::test_list_hash(&names) == list).then_some(names)
}
