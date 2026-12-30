use crate::{StagedRun, UnsettledListing, UnsettledRun};

pub trait RunSettlement: Sync {
    fn save_runs_unsettled(&self, batch: UnsettledRun<'_>) -> Result<StagedRun, String>;
    fn withdraw_run(&self, run_id: &str) -> Result<(), String>;
    fn settle_call(&self) -> Result<(), String>;
    fn save_listing_unsettled(&self, listing: UnsettledListing<'_>) -> Result<String, String>;
    fn withdraw_listing(&self, listing_id: &str) -> Result<(), String>;
}
