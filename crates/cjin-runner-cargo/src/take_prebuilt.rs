use crate::{append_builds::append_builds, call_store::CallStore, program_owner::program_owner};
use cjin_runner::BuildRecords;
use std::collections::BTreeSet;

impl CallStore<'_> {
    pub(super) fn take_prebuilt(&self, root: &str, known: &BTreeSet<String>) -> BuildRecords {
        let mut records = BuildRecords::default();
        if !self.deferred() { return records; }
        let mut batches = self.prebuilt.lock().unwrap_or_else(|e| e.into_inner());
        append_builds(&mut records, batches.extract_if(.., |batch| {
            batch.roots.iter().any(|owner| owner == root || batch.programs_only
                && known.iter().any(|program| program_owner(program) == Some(owner.as_str())))
        }));
        records
    }
}

#[cfg(test)]
#[path = "take_prebuilt_tests.rs"]
mod tests;
