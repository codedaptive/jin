use super::MissingStore;
use cjin_store::RunSettlement;

impl<'a> MissingStore<'a> {
    pub fn with_settlement(mut self, settlement: &'a (dyn RunSettlement + Sync)) -> Self {
        self.settlement = Some(settlement);
        self
    }
}
