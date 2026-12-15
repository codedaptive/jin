use super::Memory;
use cjin_store::{Receipt, Receipts};

impl Receipts for Memory {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        let id = receipt.id();
        let mut state = self.0.lock().map_err(|e| e.to_string())?;
        if !state.receipts.iter().any(|(key, _)| *key == id) {
            state.receipts.push((id.clone(), receipt.clone()));
        }
        Ok(id)
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        let state = self.0.lock().map_err(|e| e.to_string())?;
        Ok(state.receipts.iter().find(|(key, _)| key == id).map(|(_, r)| r.clone()))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        let state = self.0.lock().map_err(|e| e.to_string())?;
        Ok(state.receipts.iter().rev().find(|(_, r)| r.node == node && r.level == level && r.code == code)
            .map(|(_, r)| r.clone()))
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        let state = self.0.lock().map_err(|e| e.to_string())?;
        Ok(state.receipts.iter().rev().find(|(_, r)| r.node == node && r.level == level).map(|(_, r)| r.clone()))
    }
}
