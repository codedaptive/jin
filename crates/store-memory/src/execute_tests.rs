// codechi:test zut
use super::execute::execute;
use super::{Deadline, Memory, Unusable};
use std::sync::atomic::Ordering;
use std::time::Duration;

#[test]
fn execute_allows_only_reads_while_pruning() {
    let store = Memory::default();
    store.3.store(true, Ordering::Release);
    assert_eq!(store.access("findings", true, |_| Ok(7)), Ok(7));
    let store = store.with_deadline(Deadline::new(Duration::ZERO));
    assert_eq!(store.access("start_call", false, |_| Ok(7)),
        Err("store unusable for this call: a prune is running".into()));
    assert_eq!(store.2.held(), Some(Unusable::new("a prune is running")));
}

#[test]
fn execute_only_latches_block_faults() {
    let fault = "save_runs: refused: disputed";
    for (call, refusal, block, expected, held) in [
        ("forget_test", Some("closed"), Ok(1), Err("store unusable for this call: closed"), None),
        ("save_runs", None, Err("refused: disputed"),
            Err("store unusable for this call: save_runs: refused: disputed"),
            Some(fault)),
        ("save_receipt", None, Err("refused: disputed"), Err("refused: disputed"), None),
        ("forget_passes", None, Ok(7), Ok(7), None),
    ] {
        let store = Memory::default();
        let mut ran = false;
        let result = execute(&store, call, false, || refusal.map(Unusable::new), |_| {
            ran = true;
            block.map_err(String::from)
        });
        assert_eq!(ran, refusal.is_none(), "{call}");
        assert_eq!(result, expected.map_err(String::from), "{call}");
        assert_eq!(store.2.held(), held.map(Unusable::new), "{call}");
        assert!(!store.2.budget_only(), "{call}");
    }
}
