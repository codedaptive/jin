// codechi:test zit
use crate::store_ready::store_ready;
use cjin_discovery::MissingStore;
use cjin_store::{Deadline, History};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn an_unusable_store_runs_nothing() {
    let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    let missing = MissingStore::new(&memory);
    assert_eq!(store_ready(&missing), Ok(()));

    missing.findings().unwrap();
    let refusal = "4:store not ready, nothing run: findings: the store's reads passed their 0 s budget\n\
        tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    assert_eq!(store_ready(&missing), Err(refusal.into()));
}
