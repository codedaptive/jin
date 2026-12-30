use crate::{PendingBatch, PendingListing, StagedRun, UnsettledListing, UnsettledRun};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

mod publication_order;

const STAGED_RUN: &str = "staged-run-";
const STAGED_RESULT: &str = "staged-result-";
const STAGED_LISTING: &str = "staged-listing-";

#[derive(Default)]
pub struct PendingRuns {
    active: bool,
    staged: u64,
    batches: InEndOrder<PendingBatch>,
    listings: InEndOrder<PendingListing>,
}

impl PendingRuns {
    pub fn is_staged_id(id: &str) -> bool {
        id.starts_with(STAGED_RESULT)
    }

    pub fn stage_run(&mut self, batch: UnsettledRun<'_>, build: Option<&str>) -> StagedRun {
        let id = new_id(STAGED_RUN);
        let result_ids: Vec<String> = batch.runs.iter().map(|_| new_id(STAGED_RESULT)).collect();
        let order = self.stage_order(batch.ended_at);
        self.batches.insert(order, PendingBatch::of(batch, id.clone(), result_ids.clone(), build));
        StagedRun { id, result_ids }
    }

    pub fn stage_listing(&mut self, listing: UnsettledListing<'_>) -> String {
        let id = new_id(STAGED_LISTING);
        let order = self.stage_order(listing.ended_at);
        self.listings.insert(order, PendingListing::of(listing, id.clone()));
        id
    }

    fn stage_order(&mut self, end: SystemTime) -> (SystemTime, u64) {
        self.active = true;
        self.staged += 1;
        (end, self.staged)
    }

    pub fn withdraw_run(&mut self, id: &str) {
        self.batches.retain(|batch| batch.id != id);
    }

    pub fn withdraw_listing(&mut self, id: &str) {
        self.listings.retain(|listing| listing.id != id);
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn batches(&self) -> &[PendingBatch] {
        &self.batches.items
    }

    pub fn listings(&self) -> &[PendingListing] {
        &self.listings.items
    }
}

struct InEndOrder<T> {
    orders: Vec<(SystemTime, u64)>,
    items: Vec<T>,
}

impl<T> Default for InEndOrder<T> {
    fn default() -> Self {
        InEndOrder { orders: Vec::new(), items: Vec::new() }
    }
}

impl<T> InEndOrder<T> {
    fn insert(&mut self, order: (SystemTime, u64), item: T) {
        let at = self.orders.partition_point(|earlier| *earlier <= order);
        self.orders.insert(at, order);
        self.items.insert(at, item);
    }

    fn retain(&mut self, keep: impl Fn(&T) -> bool) {
        let mut items = self.items.iter();
        self.orders.retain(|_| items.next().is_some_and(&keep));
        self.items.retain(keep);
    }
}

fn new_id(prefix: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    format!("{prefix}{nanos:016x}-{:08x}-{n:016x}", std::process::id())
}

#[cfg(test)]
#[path = "pending_runs_tests.rs"]
mod tests;
