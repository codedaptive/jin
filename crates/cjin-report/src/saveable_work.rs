use crate::Report;

impl Report {
    pub fn saveable_work(&self) -> bool {
        self.receipt_to_write
            || self.ran.iter().skip(self.saved_runs).any(|ran| {
                ran.staged_run.is_none() && (!ran.result_id.is_empty() || ran.reads.iter().any(|row| row.isolation_file().is_some()))
            })
    }
}
