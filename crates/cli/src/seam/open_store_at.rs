use super::top_store_mode::top_store_mode;
use super::SeamError;
use std::path::Path;

pub(crate) fn open_store_at(top: &Path) -> Result<receipts::Store, SeamError> {
    receipts::open_store_mode(top, top_store_mode(top).map_or(receipts::ReceiptsMode::NotSettled, |(mode, _)| mode))
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))
}
