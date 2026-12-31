use super::UnusableStore;
use cjin_rows::Row;
use cjin_store::{Faults, Finding, History, Holder, Invocation, OpenCall, PendingTests, Prune, Pruned, Unusable};

impl History for UnusableStore {
    fn pending_of(&self, _: &[String]) -> Result<PendingTests, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_pending(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn clear_pending(&self, _: &[&str]) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn update_faults(&self, _: &[&str], _: &Faults) -> Result<Faults, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_findings(&self, _: &[Finding]) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_invocation(&self, _: &Invocation) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn start_call(&self, _: u32, _: i64) -> Result<i64, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn close_call(&self, _: i64, _: Option<&Holder>) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn prune(&self, _: &Prune) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn prune_all(&self, _: &Prune) -> Result<Pruned, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn prune_after_stop(&self, _: &Prune) -> Result<(), String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }
}
