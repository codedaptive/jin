use crate::receipt::Receipt;

/// The receipt that answers a key, and whether it is in the shared directory or only in this folder's store.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub receipt: Receipt,
    pub in_directory: bool,
}
