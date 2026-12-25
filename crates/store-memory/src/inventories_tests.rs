// codechi:test zut
use super::{Inventories, Memory};

#[test]
fn save_inventory_needing() {
    for (test, seq, unchanged) in [("first", 1, true), ("second", 2, false)] {
        let store = Memory::default();
        store.save_inventory_needing("src", "key", &[], &["first".into()], &[], None).unwrap();
        let before = store.0.lock().unwrap().clone();
        store.save_inventory_needing("src", "key", &[], &[test.into()], &[], None).unwrap();
        let state = store.0.lock().unwrap();
        let (stamp, inventory) = &state.inventories[&("src".into(), "key".into())];
        assert_eq!(*state == before, unchanged, "{test}");
        assert_eq!((state.seq, *stamp), (seq, seq), "{test}");
        assert_eq!(inventory.tests, [test], "{test}");
    }
}
