// codechi:test zut
use super::MissingStore;
use cjin_store::{Deadline, Inventories, Unusable};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn saved_listings() {
    for (name, sources, unusable, refused, expected) in [
        ("fresh_store", &[][..], false, false, &[][..]),
        ("one_save", &["py:a"][..], false, false, &["py:a"][..]),
        ("two_saves", &["py:a", "py:b"][..], false, false, &["py:a", "py:b"][..]),
        ("skipped_save", &["py:a"][..], true, false, &[][..]),
        ("refused_save", &["py:a"][..], false, true, &[][..]),
    ] {
        let memory = Memory::default().with_deadline(Deadline::new(if refused { Duration::ZERO } else { Deadline::DEFAULT }));
        if refused {
            assert!(memory.inventories_of("probe").is_err(), "{name}");
        }
        let store = MissingStore::new(&memory);
        if unusable {
            store.read::<()>(|_| Err(Unusable::new("deadline").into()));
        }
        for source in sources {
            store.save_inventory_needing(source, "key", &[], &[], &[], None, &[]).unwrap();
        }
        assert_eq!(store.saved_listings(), expected, "{name}");
    }
}
