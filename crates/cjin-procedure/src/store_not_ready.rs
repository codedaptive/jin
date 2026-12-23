use cjin_cases::{ToolFault, STORE_NOT_READY};

pub(crate) fn store_not_ready() -> ToolFault {
    ToolFault::new(STORE_NOT_READY, "The same command once the store is ready; if it stays slow, cjin prune first")
}
