// codechi:test zut
use super::{Inventories, Memory};

#[test]
fn save_inventory_needing() {
    for test in ["first", "second"] {
        let store = Memory::default();
        store.save_inventory_needing("src", "key", &[], &["first".into()], &[], None).unwrap();
        let before = store.0.lock().unwrap().clone();
        store.save_inventory_needing("src", "key", &[], &[test.into()], &[], None).unwrap();
        let state = store.0.lock().unwrap();
        let (stamp, inventory) = &state.inventories[&("src".into(), "key".into())];
        assert!(*state != before, "{test}");
        assert_eq!((state.seq, *stamp), (2, 2), "{test}");
        assert_eq!(inventory.tests, [test], "{test}");
    }
}

#[test]
fn save_failed_inventory() {
    for saves in [[None, Some("boom")], [Some("boom"), None]] {
        let store = Memory::default();
        for result in saves {
            let saved = match result {
                Some(message) => store.save_failed_inventory("src", "key", &[], message),
                None => store.save_inventory_needing("src", "key", &[], &["a".into()], &[], None),
            };
            saved.unwrap();
        }
        let state = store.0.lock().unwrap();
        let (stamp, _) = &state.inventories[&("src".into(), "key".into())];
        assert_eq!((state.seq, *stamp), (2, 2), "{saves:?}");
    }
}
