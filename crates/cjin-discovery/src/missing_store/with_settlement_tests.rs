use super::MissingStore;
use store_memory::Memory;

#[test]
fn settlement_defaults_to_none_and_keeps_the_supplied_handle() {
    let memory = Memory::default();
    let settlement = Memory::default();
    let store = MissingStore::new(&memory);
    assert!(store.settlement.is_none());
    let store = store.with_settlement(&settlement);
    assert!(store.settlement.is_some_and(|handle| std::ptr::addr_eq(handle, &settlement)));
}
