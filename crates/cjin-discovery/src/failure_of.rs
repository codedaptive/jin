use crate::FAILED;
use cjin_store::StoredInventory;

pub(crate) fn failure_of(inventory: &StoredInventory) -> Option<&str> {
    inventory.key.strip_prefix(FAILED)?.split_once('\n').map(|(_, message)| message)
}
