// codechi:test zut
use crate::children_complete::children_complete;
use cjin_store::{Receipt, Receipts};
use store_memory::Memory;

#[test]
fn every_child_must_be_stored_and_complete() {
    let store = Memory::default();
    let save = |node: &str, complete| {
        let mut receipt = Receipt::new(node.into(), "zut".into(), "code".into(), Default::default(),
            Default::default(), vec![], vec![]).unwrap();
        receipt.complete = complete;
        store.save_receipt(&receipt).unwrap()
    };
    let a = save("zone:a", true);
    let b = save("zone:b", true);
    let partial = save("zone:c", false);
    for (children, expected) in [
        (vec![], true),
        (vec![a.clone(), b], true),
        (vec![a.clone(), partial], false),
        (vec![a.clone(), "missing".into()], false),
        (vec![a, String::new()], false),
    ] {
        assert_eq!(children_complete(&store, &children), Ok(expected), "{children:?}");
    }
}
