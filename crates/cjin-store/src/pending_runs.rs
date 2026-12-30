use crate::{PendingBatch, PendingListing, UnsettledListing, UnsettledRun};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const STAGED_RESULT: &str = "staged-result-";
const STAGED_LISTING: &str = "staged-listing-";

#[derive(Default)]
pub struct PendingRuns {
    active: bool,
    batches: Vec<PendingBatch>,
    listings: Vec<PendingListing>,
}

impl PendingRuns {
    pub fn is_staged_id(id: &str) -> bool {
        id.starts_with(STAGED_RESULT)
    }

    pub fn stage_run(&mut self, batch: UnsettledRun<'_>, build: Option<&str>) -> Vec<String> {
        let ids: Vec<String> = batch.runs.iter().map(|_| new_id(STAGED_RESULT)).collect();
        let kept = PendingBatch::of(batch, ids.clone(), build);
        let at = self.batches.partition_point(|earlier| earlier.ended_ms <= kept.ended_ms);
        self.batches.insert(at, kept);
        self.active = true;
        ids
    }

    pub fn stage_listing(&mut self, listing: UnsettledListing<'_>) -> String {
        let id = new_id(STAGED_LISTING);
        let kept = PendingListing::of(listing, id.clone());
        let at = self.listings.partition_point(|earlier| earlier.ended_ms <= kept.ended_ms);
        self.listings.insert(at, kept);
        self.active = true;
        id
    }

    pub fn withdraw_run(&mut self, ids: &[String]) -> Result<(), String> {
        let named = |id: &String| ids.contains(id);
        if self.batches.iter().any(|batch| batch.ids.iter().any(named) && !batch.ids.iter().all(named)) {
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
        &self.batches
    }

    pub fn listings(&self) -> &[PendingListing] {
        &self.listings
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
