use crate::MissingStore;
use store_memory::Memory;

#[test]
fn take_staged_listings_hands_over_each_pair_once() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let pairs = vec![("one".to_owned(), "cargo:a".to_owned()), ("two".to_owned(), "py:b".to_owned())];
    store.staged.lock().unwrap().extend(pairs.clone());
    assert_eq!(store.take_staged_listings(), pairs);
    assert!(store.take_staged_listings().is_empty());
}
