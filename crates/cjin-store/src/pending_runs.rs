use crate::{PendingBatch, PendingListing, UnsettledListing, UnsettledRun};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const STAGED_RESULT: &str = "staged-result-";
const STAGED_LISTING: &str = "staged-listing-";

#[derive(Default)]
pub struct PendingRuns {
    active: bool,
    batches: InEndOrder<PendingBatch>,
    listings: InEndOrder<PendingListing>,
}

impl PendingRuns {
    pub fn is_staged_id(id: &str) -> bool {
        id.starts_with(STAGED_RESULT)
    }

    pub fn stage_run(&mut self, batch: UnsettledRun<'_>, build: Option<&str>) -> Vec<String> {
        let ids: Vec<String> = batch.runs.iter().map(|_| new_id(STAGED_RESULT)).collect();
        self.batches.insert(batch.ended_at, PendingBatch::of(batch, ids.clone(), build));
        self.active = true;
        ids
    }

    pub fn stage_listing(&mut self, listing: UnsettledListing<'_>) -> String {
        let id = new_id(STAGED_LISTING);
        self.listings.insert(listing.ended_at, PendingListing::of(listing, id.clone()));
        self.active = true;
        id
    }

    pub fn withdraw_run(&mut self, ids: &[String]) -> Result<(), String> {
        let named = |id: &String| ids.contains(id);
        if self.batches.items.iter().any(|batch| batch.ids.iter().any(named) && !batch.ids.iter().all(named)) {
            return Err("a withdrawal must name every result of a run".into());
        }
        self.batches.retain(|batch| !batch.ids.iter().any(named));
        Ok(())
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
    ends: Vec<SystemTime>,
    items: Vec<T>,
}

impl<T> Default for InEndOrder<T> {
    fn default() -> Self {
        InEndOrder { ends: Vec::new(), items: Vec::new() }
    }
}

impl<T> InEndOrder<T> {
    fn insert(&mut self, end: SystemTime, item: T) {
        let at = self.ends.partition_point(|earlier| *earlier <= end);
        self.ends.insert(at, end);
        self.items.insert(at, item);
    }

    fn retain(&mut self, keep: impl Fn(&T) -> bool) {
        let mut items = self.items.iter();
        self.ends.retain(|_| items.next().is_some_and(&keep));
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
