use super::MissingStore;
use cjin_store::{RunSettlement, REFUSED_RECEIPT};

impl MissingStore<'_> {
    pub fn settle_staged(
        &self, operation: impl FnOnce(&dyn RunSettlement) -> Result<(), String>,
    ) -> Result<bool, String> {
        let Some(settlement) = self.settlement else { return Ok(false) };
        self.guarded_write(false, || {
            self.timed(|| operation(settlement)).map(|()| true).map_err(|error| {
                if error.starts_with(REFUSED_RECEIPT) { format!("4:{error}") } else { error }
            })
        })
    }
}
