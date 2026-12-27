use crate::enclosing::enclosing;
use cjin_store::{Store, StoredInventory};

pub(crate) fn enclosing_inventories(
    db: &dyn Store, runner: &str, root: &str,
) -> Result<Vec<StoredInventory>, String> {
    let mut inventories = Vec::new();
    for folder in enclosing(root) {
        inventories.extend(db.inventories_of(&format!("{runner}:{folder}"))?);
    }
    Ok(inventories)
}

#[cfg(test)]
#[path = "enclosing_inventories_tests.rs"]
mod enclosing_inventories_tests;
