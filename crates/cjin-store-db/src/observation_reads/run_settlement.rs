use super::write_prepared_runs::WritePreparedRuns;
use crate::Database;
use cjin_store::{CallState, PendingRuns, RunSettlement, StagedRun, UnsettledListing, UnsettledRun};
use std::sync::MutexGuard;

impl Database {
    fn pending_for(&self, call: &str) -> Result<MutexGuard<'_, PendingRuns>, String> {
        self.refuse_read_only(call)?;
        let pending = self.9.lock().unwrap_or_else(|e| e.into_inner());
        let state = self.call_state();
        self.marked()?;
        match &*state {
            CallState::Tagged(_) | CallState::Open(..) => Ok(pending),
            CallState::Untagged | CallState::AgedOut(..) => Err(format!("{call}: no active call")),
        }
    }
}

impl RunSettlement for Database {
    fn save_runs_unsettled(&self, batch: UnsettledRun<'_>) -> Result<StagedRun, String> {
        Ok(self.pending_for("save_runs_unsettled")?.stage_run(batch, self.1.as_deref()))
    }

    fn withdraw_run(&self, run_id: &str) -> Result<(), String> {
        self.pending_for("withdraw_run")?.withdraw_run(run_id);
        Ok(())
    }

    fn save_listing_unsettled(&self, listing: UnsettledListing<'_>) -> Result<String, String> {
        Ok(self.pending_for("save_listing_unsettled")?.stage_listing(listing))
    }

    fn withdraw_listing(&self, listing_id: &str) -> Result<(), String> {
        self.pending_for("withdraw_listing")?.withdraw_listing(listing_id);
        Ok(())
    }

    fn settle_call(&self) -> Result<(), String> {
        let mut pending = self.pending_for("settle_call")?;
        let data: Vec<_> = pending.batches().iter().map(|batch| (batch, batch.runs(), batch.files())).collect();
        let batches: Vec<_> = data.iter().map(|(batch, runs, files)| WritePreparedRuns {
            runs, files, ids: &batch.ids, runner: &batch.runner, root: &batch.root, tools: &batch.tools,
            replaced: &batch.replaced, kept: &batch.kept, build: batch.build.as_deref(),
            builds: Some(&batch.builds), ended_ms: Some(batch.ended_ms),
        }).collect();
        let order: Vec<_> = pending.publication_order().collect();
        if !order.is_empty() {
            self.publish_pending("settle_call", &batches, pending.listings(), &order)?;
        }
        *pending = PendingRuns::default();
        Ok(())
    }
}
