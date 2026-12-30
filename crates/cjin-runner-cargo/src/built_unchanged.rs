use super::super::{listing_build::ListingBuild, Cargo};
use cjin_rows::{Row, RunEvidence};
use std::time::SystemTime;

impl Cargo<'_> {
    pub(super) fn built_unchanged(&self, rows: &[Row], started: SystemTime, batch: &mut ListingBuild,
        evidence: Option<&RunEvidence>) -> Result<(), String> {
        if let Some(file) = self.own_lock_rows(rows).map_or_else(Some, |rest| self.ctx.evaluator.changed_since(&rest, started, evidence)) {
            batch.changed = Some(file.clone());
            return Err(format!("{file} changed during the Cargo build"));
        }
        Ok(())
    }
}
