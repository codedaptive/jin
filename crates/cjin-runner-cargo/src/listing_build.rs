use super::{read_save::ReadSave, save_units::save_units, Cargo};
use cjin_runner::BuildRecords;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct ListingBuild {
    pub(super) roots: BTreeSet<String>,
    pub(super) changed: Option<String>,
    pub(super) reads: Vec<ReadSave>,
    pub(super) written: Vec<(String, Vec<String>)>,
    pub(super) kept: bool,
}

impl ListingBuild {
    pub(super) fn stage(mut self, cargo: &Cargo, store: &dyn cjin_store::BuildReads,
        (roots, for_listing): (&[String], bool), failure: Option<&cjin_runner::StepFault>) -> BuildRecords {
        let mut records = BuildRecords::default();
        if let (Some(file), Some(error)) = (&self.changed, failure) {
            cargo.build_changes.lock().unwrap_or_else(|e| e.into_inner()).extend(roots.iter().map(|root| {
                (root.clone(), (error.clone(), file.clone()))
            }));
            return records;
        }
        if !for_listing {
            if self.changed.is_none() {
                save_units(&mut (&cargo.store, &mut records), store, &self.reads, &self.written);
            }
            return records;
        }
        if self.reads.is_empty() && (self.written.is_empty() || !cargo.store.deferred()) {
            return records;
        }
        if self.roots.is_empty() {
            self.roots.extend(roots.iter().cloned());
        }
        for read in &self.reads {
            match read {
                ReadSave::Kept { unit, artifact, rows } => cargo.store.hold_build_reads(unit, artifact, rows, Default::default()),
                ReadSave::Held { unit, artifact, rows, readers } => cargo.store.hold_build_reads(unit, artifact, rows, readers.clone()),
            }
        }
        cargo.listing_builds.lock().unwrap_or_else(|e| e.into_inner()).push(self);
        records
    }
}
