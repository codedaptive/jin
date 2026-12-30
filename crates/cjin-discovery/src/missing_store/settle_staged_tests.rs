use crate::MissingStore;
use cjin_cases::ToolFault;
use cjin_store::{ReadOnlyRefusal, RunSettlement, StagedRun, UnsettledListing, UnsettledRun};
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

struct Settling(AtomicUsize);

impl RunSettlement for Settling {
    fn save_runs_unsettled(&self, _: UnsettledRun<'_>) -> Result<StagedRun, String> { unreachable!() }
    fn withdraw_run(&self, _: &str) -> Result<(), String> { unreachable!() }
    fn settle_call(&self) -> Result<(), String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn save_listing_unsettled(&self, _: UnsettledListing<'_>) -> Result<String, String> { unreachable!() }
    fn withdraw_listing(&self, _: &str) -> Result<(), String> { unreachable!() }
}

#[test]
fn settle_staged_hands_the_settlement_to_the_operation_and_says_it_completed() {
    let memory = Memory::default();
    let settlement = Settling(AtomicUsize::new(0));
    let store = MissingStore::new(&memory).with_settlement(&settlement);
    assert_eq!(store.settle_staged(|settlement| settlement.settle_call()), Ok(true));
    assert_eq!(settlement.0.load(Ordering::SeqCst), 1);
    assert!(!store.unusable());
}

#[test]
fn settle_staged_skips_without_a_settlement() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    assert_eq!(store.settle_staged(|_| panic!("no settlement")), Ok(false));
    assert!(!store.unusable());
}

fn latched_row(error: &str, reason: &str) {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    assert_eq!(store.settle_staged(|_| Err(error.into())), Ok(false));
    assert_eq!(store.unusable_reason().as_deref(), Some(reason));
    assert!(store.save_failed());
    assert_eq!(store.settle_staged(|_| panic!("latched")), Ok(false));
}

#[test]
fn settle_staged_latches_a_failed_write() {
    latched_row("4:disk full", "disk full");
}

#[test]
fn settle_staged_latches_a_refused_receipt() {
    let error = format!("{}receipt changed", cjin_store::REFUSED_RECEIPT);
    latched_row(&error, &error);
}

#[test]
fn settle_staged_gives_the_first_read_only_refusal_and_then_skips() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let refused = store.settle_staged(|_| Err(format!("{}settle_call", ReadOnlyRefusal::TAG)));
    assert_eq!(refused, Err(ToolFault::read_only_refusal("settle_call")));
    assert_eq!(store.settle_staged(|_| panic!("refused")), Ok(false));
}
