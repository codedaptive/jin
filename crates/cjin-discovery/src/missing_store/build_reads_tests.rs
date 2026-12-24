use super::MissingStore;
use cjin_store_contract::build_reads_suite;
use store_memory::Memory;

#[test]
fn missing_store_build_reads_contract() {
    let memory = Memory::default();
    build_reads_suite(|| MissingStore::new(&memory));
}
