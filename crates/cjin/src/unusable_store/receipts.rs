use super::UnusableStore;
use cjin_store::{Receipt, Receipts, Unusable};

impl Receipts for UnusableStore {
    fn save_receipt(&self, _: &Receipt) -> Result<String, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn receipt(&self, _: &str) -> Result<Option<Receipt>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn receipt_for(&self, _: &str, _: &str, _: &str) -> Result<Option<Receipt>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn latest_receipt(&self, _: &str, _: &str) -> Result<Option<Receipt>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }
}
