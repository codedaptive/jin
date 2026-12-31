// codechi:test zut
use super::{prune_listings, State};
use cjin_store::StoredInventory;
use std::collections::BTreeMap;

#[test]
fn a_file_time_lasts_only_while_a_listing_of_its_source_lists_the_file() {
    let mut state = State::default();
    let listing = StoredInventory {
        key: "k".into(), rows: vec![], tests: vec!["py:tests/b.py::case".into()], ignored: vec![],
        needs_features: None, failure: None,
        test_files: vec![
            ("py:tests/b.py::case".into(), "tests/a.py".into()),
            ("py:unlisted".into(), "tests/b.py".into()),
        ],
    };
    state.inventories.insert(("py:root".into(), "k".into()), (1, listing));
    for (source, file, ms) in [("py:root", "tests/a.py", 42), ("py:root", "tests/b.py", 7), ("py:other", "tests/a.py", 9)] {
        state.file_times.insert((source.into(), file.into()), ms);
    }
    prune_listings(&mut state, &Default::default());
    assert_eq!(state.file_times, BTreeMap::from([(("py:root".into(), "tests/a.py".into()), 42)]));
    state.inventories.clear();
    prune_listings(&mut state, &Default::default());
    assert_eq!(state.file_times, BTreeMap::new());
}
