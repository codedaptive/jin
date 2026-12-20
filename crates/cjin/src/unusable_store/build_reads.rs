use super::UnusableStore;
use cjin_rows::Row;
use cjin_store::{BuildReads, Unusable};
use std::collections::BTreeSet;

impl BuildReads for UnusableStore {
    fn programs(&self, _: &str) -> Result<BTreeSet<String>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn learn_program(&self, _: &str, _: &str) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn build_reads(&self, _: &str, _: &str) -> Result<Option<Vec<Row>>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_build_reads(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }
}
