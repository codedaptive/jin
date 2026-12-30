// codechi:test zut
use super::{Inventories, Memory};

#[test]
fn save_inventory_needing() {
    for test in ["first", "second"] {
        let store = Memory::default();
        store.save_inventory_needing("src", "key", &[], &["first".into()], &[], None, &[]).unwrap();
        let before = store.0.lock().unwrap().clone();
        let files = [(test.into(), "tests/a.rs".into()), (test.into(), "tests/b.rs".into())];
        store.save_inventory_needing("src", "key", &[], &[test.into()], &[], None, &files).unwrap();
        let state = store.0.lock().unwrap();
        let (stamp, inventory) = &state.inventories[&("src".into(), "key".into())];
        assert!(*state != before, "{test}");
        assert_eq!((state.seq, *stamp), (2, 2), "{test}");
        assert_eq!(inventory.tests, [test], "{test}");
        assert_eq!(inventory.test_files, files, "{test}");
    }
}

#[test]
fn save_failed_inventory() {
    let files = [("a".into(), "tests/a.rs".into())];
    for (saves, expected) in [([None, Some("boom")], &[][..]), ([Some("boom"), None], &files[..])] {
        let store = Memory::default();
        for result in saves {
            let saved = match result {
                Some(message) => store.save_failed_inventory("src", "key", &[], message),
                None => store.save_inventory_needing("src", "key", &[], &["a".into()], &[], None, &files),
            };
            saved.unwrap();
        }
        let state = store.0.lock().unwrap();
        let (stamp, inventory) = &state.inventories[&("src".into(), "key".into())];
        assert_eq!((state.seq, *stamp), (2, 2), "{saves:?}");
        assert_eq!(inventory.test_files, expected, "{saves:?}");
    }
}
