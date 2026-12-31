use super::KeptReads;
use cjin_rows::Row;
use std::ops::Deref;

impl Deref for KeptReads {
    type Target = [Row];

    fn deref(&self) -> &[Row] {
        &self.rows
    }
}

#[cfg(test)]
#[path = "kept_reads_deref_tests.rs"]
mod tests;
