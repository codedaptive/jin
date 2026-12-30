// codechi:test zut
use super::{insert_inventory, State, StoredInventory};

#[test]
fn listing_end_times_stay_exact_and_a_later_ordinary_save_ranks_next() {
    let mut state = State::default();
    for (key, end, expected) in [("a", Some(900), 900), ("b", Some(900), 900), ("c", None, 901)] {
        let listing = insert_inventory(&mut state, "root", StoredInventory {
            key: key.into(), rows: vec![], tests: vec![], ignored: vec![], needs_features: None,
            failure: None, test_files: vec![],
        }, end);
        assert_eq!(state.inventories[&listing].0, expected, "{key}");
    }
    assert_eq!(state.seq, 3);
}
