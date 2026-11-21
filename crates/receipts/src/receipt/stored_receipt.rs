use serde::{Deserialize, Serialize};

use super::{Receipt, RunScope};

/// A receipt the store knows of: the kind of run that made it and whether it is in the shared directory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredReceipt {
    pub receipt: Receipt,
    pub scope: RunScope,
    pub in_directory: bool,
}
