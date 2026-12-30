use super::{apply_builds::apply_builds, insert_inventory::insert_inventory, push_findings, Memory};
use cjin_store::{CallState, Held, PendingPublication, PendingRuns, RunSettlement, StagedRun, UnsettledListing, UnsettledRun};
use std::sync::MutexGuard;

impl Memory {
    fn pending_for(&self, call: &str) -> Result<MutexGuard<'_, PendingRuns>, String> {
        let pending = self.9.lock().map_err(|e| e.to_string())?;
        let tag = self.5.lock().map_err(|e| e.to_string())?;
        if let Some(error) = self.2.held() {
            return Err(error.to_string());
        }
        match *tag {
            CallState::Tagged(_) | CallState::Open(..) => Ok(pending),
            CallState::Untagged | CallState::AgedOut(..) => Err(format!("{call}: no active call")),
        }
    }
}

impl RunSettlement for Memory {
    fn save_runs_unsettled(&self, batch: UnsettledRun<'_>) -> Result<StagedRun, String> {
        Ok(self.pending_for("save_runs_unsettled")?.stage_run(batch, self.7.as_deref()))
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
        if !pending.batches().is_empty() || !pending.listings().is_empty() {
            self.access_holding("settle_call", |state, own, tracking| {
                if !tracking {
                    return Err("no active call".into());
                }
                let mut held = Held::default();
                let mut changed = false;
                for publication in pending.publication_order() {
                    let builds = match publication {
                        PendingPublication::Run(index) => {
                            let batch = &pending.batches()[index];
                            let (saved, wrote) = self.save_replacing_into(
                                state, (&batch.runs(), &batch.files()), (&batch.runner, &batch.root, &batch.tools),
                                (&batch.replaced, &batch.kept), own, Some(batch),
                            );
                            held.results.extend(saved.results);
                            changed |= wrote;
                            &batch.builds
                        }
                        PendingPublication::Listing(index) => {
                            let listing = &pending.listings()[index];
                            if let Some(inventory) = &listing.inventory {
                                held.listings.push(insert_inventory(
                                    state, &listing.source, inventory.clone(), Some(listing.ended_ms),
                                ));
                            }
                            if let Some(finding) = listing.note_finding() {
                                push_findings(state, &[finding]);
                                changed = true;
                            }
                            &listing.builds
                        }
                    };
                    changed |= apply_builds(state, builds);
                }
                Ok(((), held, changed))
            })?;
        }
        *pending = PendingRuns::default();
        Ok(())
    }
}
