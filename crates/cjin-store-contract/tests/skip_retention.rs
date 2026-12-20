// codechi:test zit
mod support;

use cjin_rows::{Row, WT};
use std::cell::RefCell;
use support::{both, prune, run};

#[test]
fn skip_only_codes_never_push_a_result_out() {
    let outputs = RefCell::new(Vec::new());
    both(|store| {
        let mut ids = Vec::new();
        for key in ["k1", "k2", "k3", "k4", "k5"] {
            ids.push(store.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap());
        }
        for key in ["k6", "k7"] {
            store.save_run(&run(key, "skipped", &[Row::new(WT, key, key)])).unwrap();
        }
        store.prune(&prune()).unwrap();
        outputs.borrow_mut().push(ids.iter().map(|id| store.output_for(id).unwrap()).collect::<Vec<_>>());
    });
    let expected = vec![Some("log".to_string()); 5];
    assert_eq!(outputs.into_inner(), vec![expected.clone(), expected], "memory, database");
}

#[test]
fn the_sixth_newest_skip_only_code_is_removed() {
    let outputs = RefCell::new(Vec::new());
    both(|store| {
        let mut ids = Vec::new();
        for key in ["k1", "k2", "k3", "k4", "k5"] {
            ids.push(store.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap());
        }
        for key in ["k6", "k7", "k8", "k9", "k10", "k11"] {
            ids.push(store.save_run(&run(key, "skipped", &[Row::new(WT, key, key)])).unwrap());
        }
        store.prune(&prune()).unwrap();
        outputs.borrow_mut().push(ids.iter().map(|id| store.output_for(id).unwrap()).collect::<Vec<_>>());
    });
    let expected = [Some("log"), Some("log"), Some("log"), Some("log"), Some("log"), None,
        Some("log"), Some("log"), Some("log"), Some("log"), Some("log")]
        .map(|output| output.map(String::from)).to_vec();
    assert_eq!(outputs.into_inner(), vec![expected.clone(), expected], "memory, database");
}
