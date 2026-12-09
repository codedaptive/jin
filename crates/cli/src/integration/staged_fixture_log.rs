//! staged_fixture_log: a fixture's log bytes staged into a store, for a test that publishes a receipt.
//! No sibling unit test: it writes a real store; every integration test that publishes a fixture receipt uses it.

use super::scratch_repo::Scratch;

/// Writes `bytes` to `log` in a fresh scratch folder outside any repository and stages it into `store`.
pub(crate) fn staged_fixture_log(store: &receipts::Store, bytes: &[u8]) -> receipts::StagedLog {
    let folder = Scratch::new();
    let log = folder.0.join("log");
    std::fs::write(&log, bytes).unwrap();
    store.stage_log_path(&log).unwrap()
}
