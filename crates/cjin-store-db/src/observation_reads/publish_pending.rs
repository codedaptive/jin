use super::write_prepared_runs::WritePreparedRuns;
use crate::pruning::sweep_sets::sweep_sets;
use crate::Database;
use cjin_store::{CallState, Held, PendingListing, UnsettledListingOutcome};
use std::time::Instant;

impl Database {
    pub(super) fn publish_pending(
        &self, call: &str, batches: &[WritePreparedRuns<'_>], listings: &[PendingListing],
    ) -> Result<(), String> {
        let own = match &*self.call_state() {
            CallState::Open(_, id) => Some(*id),
            _ => None,
        };
        self.publish(call, Instant::now(), || {
            batches.iter().flat_map(|batch| batch.rows())
                .chain(listings.iter().flat_map(|item| &item.inventory.rows)).cloned().collect()
        }, |inputs| {
            let runs = batches.iter().map(|batch| batch.prepare(inputs, &self.8)).collect::<Result<Vec<_>, _>>()?;
            let mut prepared = Vec::with_capacity(listings.len());
            for item in listings {
                let inv = &item.inventory;
                let outcome = match &inv.failure {
                    Some(failure) => UnsettledListingOutcome::Failed { failure },
                    None => UnsettledListingOutcome::Listed {
                        tests: &inv.tests, ignored: &inv.ignored, needs_features: inv.needs_features.as_ref(),
                        test_files: &inv.test_files,
                    },
                };
                prepared.push(Self::prepare_listing(inputs, &item.source, &inv.key, &inv.rows, outcome)?.at(item.ended_ms));
            }
            Ok((runs, prepared))
        }, |_, prepared, _| Ok(Some(prepared)), |store, (runs, prepared), replaced| {
            let mut unread = vec![];
            let written = (|| {
                let mut held = Held::default();
                for (batch, records) in batches.iter().zip(runs) {
                    batch.write(self, store, records, own, &mut unread)?;
                    held.results.extend_from_slice(batch.ids);
                }
                for listing in prepared {
                    held.listings.push(listing.write(store)?);
                }
                sweep_sets(store, replaced.clone(), &mut unread)?;
                Ok(held)
            })();
            self.meet(unread);
            written
        }).map_err(|e| self.failure(call, e))
    }
}
