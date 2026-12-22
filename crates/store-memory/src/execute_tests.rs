use super::{execute::execute, Memory, Unusable};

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
