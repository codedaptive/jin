use super::MissingStore;
use crate::draft_inventory::DraftInventory;
use std::sync::PoisonError;

impl MissingStore<'_> {
    pub(crate) fn draft_listing_inventory(&self, source: &str, inventory: impl FnOnce() -> DraftInventory) -> bool {
        let mut drafts = self.drafts.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(draft) = drafts.get_mut(source) else { return false };
        draft.inventory = Some(inventory());
        true
    }
}
