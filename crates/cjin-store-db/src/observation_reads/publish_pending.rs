use super::record::Record;
use super::write_prepared_runs::WritePreparedRuns;
use crate::pruning::sweep_sets::sweep_sets;
use crate::reads::build_record::BuildRecord;
use crate::reads::upsert_findings::upsert_findings;
use crate::Database;
use cjin_store::{CallState, Held, PendingBuilds, PendingListing, PendingPublication, StoredInventory, UnsettledListingOutcome};
use std::time::Instant;

enum Prepared<L> {
    Run(usize, Vec<Record>),
    Listing(usize, Option<L>),
}

impl Database {
    pub(super) fn publish_pending(
        &self, call: &str, batches: &[WritePreparedRuns<'_>], listings: &[PendingListing], order: &[PendingPublication],
    ) -> Result<(), String> {
        let own = match &*self.call_state() {
            CallState::Open(_, id) => Some(*id),
            _ => None,
        };
        self.publish(call, Instant::now(), || {
            batches.iter().flat_map(|batch| batch.rows())
                .chain(listings.iter().filter_map(|item| item.inventory.as_ref()).flat_map(|inv| &inv.rows))
                .cloned().collect()
        }, |inputs| {
            let mut prepared = Vec::with_capacity(order.len());
            for &publication in order {
                let (owner, builds) = match publication {
                    PendingPublication::Run(i) => {
                        (Prepared::Run(i, batches[i].prepare(inputs, &self.8)?), batches[i].builds)
                    }
                    PendingPublication::Listing(i) => {
                        let item = &listings[i];
                        let listing = item.inventory.as_ref().map(|inv| {
                            Self::prepare_listing(inputs, &item.source, &inv.key, &inv.rows, outcome(inv))
                                .map(|listing| listing.at(item.ended_ms))
                        }).transpose()?;
                        (Prepared::Listing(i, listing), Some(&item.builds))
                    }
                };
                prepared.push((owner, prepare_builds(builds)?));
            }
            Ok(prepared)
        }, |_, prepared, _| Ok(Some(prepared)), |store, prepared, replaced| {
            let mut unread = vec![];
            let written = (|| {
                let mut held = Held::default();
                for (owner, builds) in prepared {
                    for build in builds {
                        build.write(store, |item| unread.push(item))?;
                    }
                    match owner {
                        Prepared::Run(i, records) => {
                            batches[i].write(self, store, records, own, &mut unread)?;
                            held.results.extend_from_slice(batches[i].ids);
                        }
                        Prepared::Listing(i, listing) => {
                            if let Some(listing) = listing {
                                held.listings.push(listing.write(store)?);
                            }
                            upsert_findings(store, listings[i].note_finding().as_slice(), &mut unread)?;
                        }
                    }
                }
                sweep_sets(store, replaced.clone(), &mut unread)?;
                Ok(held)
            })();
            self.meet(unread);
            written
        }).map_err(|e| self.failure(call, e))
    }
}

fn outcome(inv: &StoredInventory) -> UnsettledListingOutcome<'_> {
    match &inv.failure {
        Some(failure) => UnsettledListingOutcome::Failed { failure },
        None => UnsettledListingOutcome::Listed {
            tests: &inv.tests, ignored: &inv.ignored, needs_features: inv.needs_features.as_ref(),
            test_files: &inv.test_files,
        },
    }
}

fn prepare_builds(builds: Option<&PendingBuilds>) -> Result<Vec<BuildRecord<'_>>, String> {
    let Some(builds) = builds else { return Ok(vec![]) };
    let mut records = Vec::with_capacity(builds.reads.len() + builds.writes.len());
    let stamp = (!builds.reads.is_empty()).then(|| builds.read_stamp());
    for (unit, artifact, rows) in &builds.reads {
        records.push(BuildRecord::reads(unit, artifact, rows, stamp.clone())?);
    }
    for (unit, files) in &builds.writes {
        records.push(BuildRecord::writes(unit, files)?);
    }
    Ok(records)
}
